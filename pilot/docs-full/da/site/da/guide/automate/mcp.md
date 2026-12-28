+++
title = "AI-agenter (MCP)"
description = "Lad en AI-agent styre CamCraft: konfiguration, kørselstilstande, værktøjer, fortrydelse og sikkerhed."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

CamCraft indeholder en [Model Context Protocol](https://modelcontextprotocol.io)-server (MCP). En AI-agent, der er forbundet til den, kan opbygge et job på samme måde, som du ville gøre det i vinduet: importere en model, definere materialet, tilføje værktøjer og operationer, generere værktøjsbaner, verificere dem, postprocessere NC-programmet og fortryde det, den har gjort. Hver ændring, en agent foretager, kører den samme fortrydelige kommando, som vinduet bruger, så kontrollerne og fortrydelseshistorikken opfører sig ens.

## Start af serveren

Serveren er en del af kommandolinjeværktøjet:

```
camcraft-cli mcp
```

Den taler JSON-RPC 2.0 over standard input og output med én meddelelse pr. linje (MCP's stdio-transport), så intet andet nogensinde skrives til stdout. Normalt kører du den ikke manuelt: en MCP-klient starter den som en underproces og kommunikerer med den.

### Kørselstilstande

| Tilstand | Start | Hvad agenten styrer |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Ét dokument, som serveren holder i hukommelsen. Intet vindue. |
| **Tilknyttet den åbne app** | Start appen med `camcraft-ui --mcp-port <port>` (eller sæt `CAMCRAFT_MCP_PORT`), og derefter kører klienten `camcraft-cli mcp --connect 127.0.0.1:<port>` | Dokumentet i det åbne vindue, live: du ser agenten arbejde, og dens trin havner i vinduets fortrydelseshistorik. |

Den tilknyttede tilstand er slået fra, medmindre du beder om den. Appen lytter kun på loopback-adressen (127.0.0.1), betjener én klient ad gangen og afbryder som standard en klient, der ikke sender en komplet linje i 300 sekunder. En aktiv `--mcp-port`-session viger også efter 30 minutter (eller efter `--mcp-idle-timeout`, når det er længere), hvis en anden klient venter på at oprette forbindelse. En klient i kø, der har sendt en meddelelse før en ren lukning, tæller stadig som ventende, fordi TCP ikke kan skelne en ren lukning fra en halvlukning af skrivesiden, der venter på et svar. Port `0` vælger en ledig port.

Angiv `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` for at få et længere tidsrum uden aktivitet. `CAMCRAFT_MCP_IDLE_TIMEOUT` giver den samme værdi; kommandolinjeindstillingen har forrang. Brug ikke-negative hele sekunder, der kan være i et 64-bit heltal uden fortegn. `0` deaktiverer udløb ved inaktivitet, også efter godkendelse på UI-forbindelsen, og deaktiverer, at sessionen viger efter 30 minutter. En tom miljøvariabel giver standardværdien. En ugyldig værdi stopper opstarten med en fejl, der nævner den ved navn. UI-forbindelsen kræver stadig en gyldig hello inden for fem sekunder. Linjegrænser, ejerskab for én klient og nedlukning er uændrede. Sæt denne indstilling på appen, ikke på stdio-broen. Broen genopretter ikke automatisk forbindelsen, når appen lukker den.

<a id="setting-up-an-mcp-client"></a>

### Opsætning af en MCP-klient

Brug en **local stdio**-server i din klient. Klienten starter `camcraft-cli`; indtast ikke appens TCP-adresse som en HTTP- eller SSE-URL. Den tilknyttede tilstand bruger stadig CLI som stdio-bro.

Disse instruktioner er kontrolleret mod CamCraft-kildekoden efter v0.26.0 og den linkede klientdokumentation. Klienternes menuer kan ændre sig.

#### Find den installerede eksekverbare fil

Brug den fulde sti, ikke en kommando uden sti, som afhænger af klientens PATH. Behold hele installationen, inklusive dens ressourcefiler.

| OS og installation | Sti til CLI | Sti til appen for tilknyttet tilstand |
|---|---|---|
| macOS, appen flyttet til `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows-installationsprogram, standardmappe pr. bruger | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Windows, transportabel zip | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB eller RPM | `/usr/lib/camcraft/camcraft-cli` (også pakket ind af `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (også pakket ind af `/usr/bin/camcraft`) |
| Linux-tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

På macOS ændrer en anden placering af appen præfikset. Windows-installationsprogrammet installerer som standard pr. bruger. Dets tilstand **all users** foreslår i stedet `%ProgramFiles%\camcraft`. Begge mapper kan ændres. Brug den faktiske mappe fra genvejens destination. Udvid `%LOCALAPPDATA%` eller `%ProgramFiles%` til den fulde sti, før du sætter den ind i en klientpost; disse forkortelser i tabellen er ikke variabler, der virker på tværs af klienter. Et transportabelt arkiv kan udpakkes hvor som helst. For AppImage, Flatpak eller Snap skal du bruge den pågældende pakkes startmekanisme; gå ikke ud fra, at pakkens interne eksekverbare fil har samme sti som i tarball-arkivet.

Mapperne til Windows og Linux skal have `assets/posts` og `assets/machines` ved siden af den eksekverbare fil. macOS-pakken har dem under `Contents/Resources/assets`. Symbolske links til den installerede eksekverbare fil understøttes siden v0.25.0. En **kopi** af den binære fil alene er ikke en installation: den kan ikke finde disse ressourcefiler. Flyt den ikke ud af dens mappe.

Eksemplerne nedenfor bruger stien på macOS. Erstat den med din installerede sti før brug. I JSON skal omvendte skråstreger i Windows escapes, for eksempel `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. I TOML kræver en literal streng som `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` ingen dobbelte omvendte skråstreger. Sæt ikke shell-anførselstegn inde i en kommandoværdi i JSON eller TOML.

#### Vælg headless eller tilknyttet

| Klient | Konfiguration for headless | Konfiguration for tilknyttet |
|---|---|---|
| Claude Code | `claude mcp add` med det sidste argument `mcp`, vist nedenfor | Samme kommando med `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | Samme post med `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | Samme tabel med `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | Samme post med `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

I **tilknyttet** tilstand skal du først starte den installerede app. I en macOS Terminal:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

På Linux sætter du den fulde sti til den installerede app i anførselstegn på samme måde. I Windows PowerShell skal du bruge kaldsoperatoren og din faktiske sti, for eksempel:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Hold denne app åben. Brug den samme port i klientkonfigurationen. Afbryd andre tilsluttede klienter: appen betjener én ad gangen. Ved port `0` skal du aflæse den valgte port i appens log og erstatte `7777` nedenfor. Headless-tilstand kræver ingen app og deler ikke det åbne vindues dokument eller fortrydelseshistorik. Hver headless-proces har sit eget dokument i hukommelsen. Gem projektet udtrykkeligt, hvis du har brug for at bevare senere ændringer, efter at processen afsluttes.

#### Claude Code

Kør **én** af disse kommandoer i din shell. Indstillingerne før `--` hører til Claude Code; kommandoen og argumenterne efter den hører til CamCraft. Brugeromfanget (user scope) gemmer elementet i `~/.claude.json`, på tværs af projekter.

Headless:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Tilsluttet:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

På Windows skal du bruge den samme kommando med en Windows-sti til den eksekverbare fil i anførselstegn. Sæt ikke `&` foran den sti: det er Claude Code, ikke PowerShell, der starter den. For at skifte tilstand skal du fjerne det gamle element med `claude mcp remove --scope user camcraft` og derefter tilføje den anden form. Start en ny Claude Code-session. Brug `claude mcp get camcraft` eller `/mcp` til at se forbindelsesstatus og værktøjstilladelser. Se [Claude Codes MCP-reference](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Åbn **Settings > Developer > Edit Config**. Flet `camcraft`-elementet ind i det eksisterende `mcpServers`-objekt; behold dine andre servere.

| Operativsystem | Konfigurationsfil |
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

Tilsluttet, efter at appens lytter er startet:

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

Gem, afslut Claude Desktop helt, og åbn det derefter igen. Se efter CamCraft-værktøjerne under **Connectors**. CamCraft selv kræver ingen Node.js- eller `npx`-wrapper. Se den officielle [vejledning i opsætning af lokale servere](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Flet **én** tabel ind i `~/.codex/config.toml` (eller konfigurationen under din brugerdefinerede `CODEX_HOME`). Erklær ikke den samme tabel to gange. Filen `.codex/config.toml` i et betroet projekt kan også indeholde dette element.

Headless:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Tilsluttet:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Start en ny Codex-session. `codex mcp list` viser registrerede servere; brug `/mcp` i terminalklienten til at se de tilgængelige værktøjer. Se [Codex' MCP-reference](https://developers.openai.com/codex/mcp).

#### Cursor

Brug `.cursor/mcp.json` i projektet, eller `~/.cursor/mcp.json` til alle projekter på denne computer. Flet serveren ind i det eksisterende objekt. Dette er lokale indstillinger til editor/CLI, ikke en opsætning af en hostet Cloud Agent.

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

Tilsluttet:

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

Gem filen. Kontrollér serveren i Cursors MCP-indstillinger, aktivér den, og forbind den igen om nødvendigt. Lad godkendelse af værktøjer være slået til under den første kontrol. Se [Cursors MCP-reference](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Fejlfinding af forbindelsen

| Symptom | Kontrol og handling |
|---|---|
| Den eksekverbare fil blev ikke fundet, `ENOENT`, eller processen kan ikke starte | Kontrollér den fulde sti fra klientens miljø. Hold mellemrum inden for én kommandostreng. Brug `camcraft-cli.exe` på Windows. PATH i en terminal kan være forskellig fra PATH i en desktopklient. |
| `no posts folder found` eller `no machines folder found` | Gendan den komplette pakke. Brug dens installerede eksekverbare fil eller et symbolsk link, ikke en kopieret binær fil. En vellykket værktøjsliste beviser ikke i sig selv, at postprocessorfilerne er til stede. |
| `camcraft-cli: mcp --connect ...` melder, at forbindelsen blev afvist | Start først appen med `--mcp-port 7777`. Brug den samme port. Konfigurér ikke HTTP/SSE. |
| Tilsluttet klient venter eller afbryder forbindelsen | Afbryd den anden klient. Forbind igen efter timeouten på fem minutters inaktivitet. Kontrollér appens log og klientens MCP-log. |
| Ingen værktøjer efter en ændring af konfigurationen | Kontrollér JSON/TOML-syntaksen, genstart klienten eller forbind den igen, og se dens serverstatus og tilladelser. |
| Et værktøj afviser en filsti | Læs den angivne årsag. Brug en absolut sti på den computer, der kører serveren. Kontrollér adgangen og værktøjets begrænsninger. I live-tilstand afviser `open_project` og `new_document` at erstatte det åbne dokument; brug File > Open eller File > New i appen. Svæk ikke en afvisning for at få en test til at bestå. |

## Hvad en agent kan

Det sædvanlige forløb er `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Serverens svar på klientens første besked siger det samme, og `get_job` returnerer når som helst hele dokumentet. Den aktuelle, autoritative værktøjsliste er det, som klientens `tools/list`-kald returnerer; grupperne nedenfor er værktøjerne i den aktuelle `main`.

| Område | Værktøjer |
|---|---|
| Dokument og historik | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Hjælp | `list_tips` |
| Modeller, modelgrupper og delte geometrier | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF- og SVG-profiler | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Graveringstekst | `insert_text` |
| Hurtige operationer (former ud fra mål) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Tekst med omridsskrifttype (lukkede former) | `insert_outline_text` |
| Opspændinger og nulpunktforskydninger | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Emneholdere og emneopspænding | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Værktøjer og holdere | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materialer og skæredata | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Opspændingsark | `export_setup_sheet_pdf` |
| Simuleringsjob | `export_sim_job` |
| Værktøjslegemer og -numre | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Værktøjskomponenter og sammensatte enheder | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operationer | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Mønstermapper | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Hulmønstre ud fra tal (ingen model) | `add_hole_pattern` |
| Pladenesting (tilstandsløst layout) | `nest_sheet` |
| Ét udvalgt hul ind i eller ud af en hulliste | `add_picked_hole`, `remove_picked_hole` |
| Et skråt plan (3+2) for en planoperation ud fra én udvalgt plan flade | `set_tilt_from_face` |
| Udvælgelse af geometri | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generering, verificering, postprocessering | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Nominel Agie-inspektion | `create_agie_inspection`, `export_agie_inspection` |
| Import af sondemålinger | `import_probe_results` |

Værktøjerne til dokumentfaner virker kun i et tilsluttet live-vindue. `list_documents` returnerer stabile ID'er og angiver den aktive fane. `activate_document` og `close_document` afviser, mens en postprocessor kører eller stopper. Andre MCP-værktøjer arbejder på den aktive fane; faneskift i GUI'en meddeles ikke til agenten. Arbejde, der er sat på pause, venter, indtil dets fane er aktiv igen.

En delt geometri er en navngivet udvalgsliste, som operationer vil kunne dele; operationer kan endnu ikke linke til en. `create_shared_geometry` tager `picks` (`list_features`-ID'er på maskindelsmodeller eller DXF-profiler; nøjagtige gentagelser udelades) og en valgfri etiket og giver geometrien en stabil `GeometryN`-nøgle. Værktøjerne til omdøbning og sletning tager nøglen eller etiketten. Omdøbning bevarer nøglen og udvalgene; sletning rører ingen model, og fortryd bringer dens udvalg tilbage. Hver ændring er ét fortryd-trin, og et ugyldigt udvalg, en tom eller allerede brugt etiket eller et ukendt navn afvises uden ændringer, og meddelelsen nævner det ved navn. `list_shared_geometries` kan kun læse. De delte geometrier gemmes i projektfilen; et projekt, der indeholder en, kan ikke åbnes af en ældre version.

`list_tips` returnerer tippene fra Hjælp som data. Det er skrivebeskyttet og ændrer hverken dokumentet eller fortrydelseshistorikken. De samme fire tips findes under **Help > Tips** i vinduet, og startsiden kan vise ét tip under de normale handlinger. Tippet på startsiden er skjult, mens en generering, en import, AI-arbejde eller en forberegning af råmaterialet kører. **Don't show again** gemmes i brugerens egne indstillinger, og **Help > Tips** er fortsat tilgængelig og kan gendanne tippet på startsiden. **Show me** åbner vejledningssiden for et tip.

`finish_setup_guide` opretter en ny opspænding i ét kald. Dets valgfrie `builtin` eller `path` giver opspændingen sin egen maskine, og dets valgfrie `post` (navnet på en indbygget postprocessor fra `list_posts`) giver den sin egen postprocessor; udelades `post`, følger den dokumentets postprocessor. Et kald, der indstiller en postprocessor, spørger først, ligesom enhver ændring af postprocessoren gør.

`list_operation_types` returnerer parametrene for hver operationstype samt deres typer og standardværdier; `list_tool_catalog` og `list_holder_library` returnerer de indbyggede værktøjer og holdere, som en agent kan tilføje. `list_tool_catalog` tager et filter: `kind` (for eksempel `"drill"`), et `min_diameter` / `max_diameter`-interval i mm, `query` (tekst i navnet) og `compact: true` for korte rækker. Hele kataloget er for langt til svargrænsen i AI-chatpanelet.

`import_model` svarer med `source`, `path` og `sha256` for den fil, som modellen er linket til, både ved en første import og ved en opdatering. Det accepterer SolidCraft-filer af typen `.sc` og `.solidcraft`. En opdatering giver også `changes`, gør modellens operationer forældede og hverken genererer eller postprocesserer. `set_model_link` hører til det kerneværktøjssæt, som AI Chat-panelet sender til en lokal model.

`turn_part` drejer maskindelene i en opspænding, ligesom drejerækkerne på siden Setups gør. `deg` er tre vinkler om X, Y og Z: maskindelene drejes **til** disse vinkler regnet fra, som de er modelleret, eller, med `by: true`, **med** vinklerne fra den stilling, de har nu. `pivot` holder maskindelens punkt på WCS-nulpunktet (`wcs_origin`, standard) eller holder centrum af maskindelenes afgrænsningsboks på plads (`part_centre`). `setup` angiver opspændingen; uden det bruges den aktive opspænding. Et kald er ét fortryd-trin. Det afvises med en meddelelse, der nævner det pågældende ved navn, ved en ukendt opspænding, en `deg`, der ikke er tre tal, en anden pivot, en opspænding uden maskindele og en drejning, der ikke ændrer noget.

`add_operation` og `edit_operation` tager `rest.source` med et af de to ord, som `list_operation_types` viser, `entered_tool` eller `previous_operations`. En nøgle, som rest-gruppen ikke har, såsom `rest.previous_tool`, afvises stadig, og meddelelsen nævner den ved navn.

For en `Drill`-operation er `top_z` borecyklussernes R-plan (hvor ilgangsbevægelsen stopper, og tilspændingsbevægelsen starter, ikke hullets munding). En ny `Drill` sætter som standard `top_z` til 2 mm over modellens top (eller 2 mm over råmaterialets top for `add_hole_pattern`). Hvis `top_z` sættes på toppen af et hul, genereres og postprocesseres der stadig, med en `R plane on hole top:`-bemærkning.

For en `Contour`-operation tager `add_operation` og `edit_operation` de valgfrie `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, standardværdier `0.25`, `1`, `0`) og `finish_feed` (positiv mm/min). Hvis `"finish": {}` angives, aktiveres sekvensen med sine standardværdier, `"finish": null` fjerner den, `"finish_feed": null` fjerner tilsidesættelsen af tilspændingen, så færdigbearbejdnings- og fjedergennemløb arver `feed`, og udelades en af nøglerne, bevares dens aktuelle værdi.

`add_accessory` tager `preset` for en blød indspændingsbakke, en af de ni standardstørrelser (se [Emneopspænding](@/guide/set-up/workholding.md)). `add_accessory` og `set_accessory` tager `bolt_centres`, `screw` og `material` for en blød indspændingsbakke; `null` rydder boltcentrene eller skruen. En ukendt forindstilling, en `preset` på en anden type tilbehør og et ukendt materiale afvises, og meddelelsen nævner dem ved navn.

### Værktøjsreference og prompt til lokale modeller

`camcraft-cli mcp reference` udskriver en Markdown-tabel over alle værktøjer med deres argumenter og fulde beskrivelse. Den læser den samme tabel som `tools/list`, så den er aldrig forældet. `camcraft-cli mcp prompt` udskriver en kompakt prompt til en lokal model (for eksempel via Ollama, LM Studio eller `llama-server`): arbejdsreglerne og derefter én linje pr. værktøj. Forudindstillingen Local Prompt-JSON i panelet AI Chat sender de samme regler.

### Opretning og nulpunkter

`align_part_cylinder` tager et `pick` på en cylindervæg fra `list_features`. Vælg `target: "x"`, `"y"` eller `"z"` (standard er Z). Det valgfrie `flip` vender aksen om; `angle_deg` drejer den oprettede maskindel om den. Dette ændrer maskindelens opretning, ikke WCS.

`place_setup_origin` bevarer WCS-rotationen. Sæt `source` til `model_box` eller `stock_box` med `point: "corner"` eller `"centre"`. Brug `source: "vertex"` med et `pick` på et hjørnepunkt til at placere det på en feature. Begge værktøjer accepterer en navngivet `setup`; udelades den, bruges den aktive opspænding. Hver ændring er ét fortryd-trin.

### Indstillinger for postprocessor

`get_post_options {}` læser dokumentets indstillinger. Angiv `setup` for at læse en navngivet opspændings gældende indstillinger og tilstanden `follows_document`. `set_post_options` bruger det samme eksplicitte mål: uden `setup` ændres dokumentet, også når en anden opspænding er aktiv. Udeladte felter beholder deres nuværende værdier.

For eksempel giver `set_post_options {"setup":"Finish","per_op":true}` Finish sine egne indstillinger. `set_post_options {"setup":"Finish","follow":true}` får den til igen at følge dokumentet. Kombiner ikke `follow: true` med indstillingsfelter. Indstillingerne omfatter `skip_stops`, `per_op`, `threading` (`g32` eller `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` og `explain`. Læs `tools/list` for de accepterede værdier.

`detect_holes` rapporterer de huller, den ikke opretter, i sit felt `skipped`: læs det, før du går ud fra, at hvert hul er blevet til en operation. En afvist Udboring-operation (Bore) erstattes ikke stiltiende af en Bor-operation (Drill). Med `model` har hvert hul et `floor`: `through`, `confirmed` eller `unresolved` (hullet munder ud i fri luft, ikke en bund).

### Ekstern NC-simulering

`simulate_gcode` er tilgængelig via headless MCP over lokal stdio. Angiv en betroet, lokal, almindelig UTF-8-fil under serverens arbejdsmappe. Kontrollen af filstien er en konvention for betroede input. Et element i en mappe kan ændre sig mellem kontrollen og åbningen. Filer er begrænset til 16 MiB og en parsergrænse på 100,000 (hundrede tusind) bevægelser. Faste cyklusser tæller med deres anslåede udfoldning, før de kører. Angiv `path` og den faktiske `initial_position_mm` som `[X, Y, Z]` i arbejdskoordinatsystemet for den første bevægelse. Brug `tool_map` til at knytte et værktøjsnummer i programmet til et værktøj i dokumentet, for eksempel `{"7":"EM-0400-2FL"}`. Andre T-numre bruger dokumentets værktøjsnumre. Angiv `setup` for at vælge en navngivet opspænding, eller udelad den for at bruge den aktive opspænding. `dialect` har standardværdien `rs274`. Se `tools/list` for de understøttede ISO G-kode-dialekter til fræsning. PICOMAX Klartext ligger uden for dette værktøjs område.

Svaret indeholder antal sektioner og bevægelser, det samplede råemne og afvigelsen, når opspændingen har et mål. Fund har kildelinjenumre, når de findes. Problemer og noter, der gælder hele programmet, beskriver kontroller, som ikke har nogen kildelinje, eller som ikke kunne udføres. Emneholdere vurderes ud fra deres lukkede gitre, ligesom i `verify`, så et værktøj kan passere gennem mellemrummet i en maskinskruestik. En emneholder uden et lukket gitter vurderes ud fra sin omsluttende kasse. Rapporten lader dokumentet og dets genererede operationer være uændrede.

### Postprocessor-scripts

`list_posts {}` viser de indbyggede postprocessorer og brugerens `.cps`-filer. Hver række angiver de understøttede maskintyper, programenheder, filtypenavn og erklærede indstillinger. `select_post {"post":"Haas"}` vælger dokumentets postprocessor i ét fortryd-trin. Angiv en `.cps`-filsti for et brugerdefineret script eller `null` for standarden.

`preview_post` kører et script og returnerer programteksten uden at skrive en fil. Angiv `source` eller `path` og en `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Udelad `sample` for at bruge dokumentets operationer og deres monterede maskiner. Angiv `machine` kun til en sample. En scriptfejl returnerer `ok: false` og fejllinjen, talt fra en. `findings` giver advarslerne i samme form som fundene fra `verify`.

Når programporten eller en advarsel afviser `post` eller `preview_post`, beholder svaret sin tekst og tilføjer struktureret indhold: `reason` (den samme tekst) og `findings`, i samme form som fundene fra `verify`. En skrevet `post` angiver sine egne advarsler i `findings`.

`save_post_script {"file":"my-post","source":"..."}` gemmer under `CAMCRAFT_POSTS` eller under `camcraft/posts` i brugerens datamappe. Angiv et filnavn uden sti. Brug `"overwrite": true` til at erstatte en eksisterende fil. Den kørende app spørger, før den gemmer eller vælger en postprocessor. Start den headless server (`camcraft-cli mcp`) med `--allow-post-save` for at tillade, at der gemmes.

`get_readback {}` kører dokumentets monterede postprocessor uden at skrive en fil. Den kan kontrollere ét program fra den indbyggede Heidenhain Klartext-postprocessor i et understøttet koordinatsystem. Den vejledende rapport angiver `verdict`, `blocks_post`, `findings` og antallet af udeladte fund (`more`). Hvert fund angiver en regel, en alvorlighed, en programlinje eller `null` og en meddelelse. For output, der ikke understøttes, er resultatet `not-checked`, og rapporten angiver årsagen. Hvis postprocessoren afviser programmet, returnerer værktøjet denne afvisning. Svaret fra `post` indeholder en `readback`-rapport for det program, det skrev, også når der bruges en tilsidesættelse af postprocessoren.

<a id="agie-nominal-inspection"></a>

### Nominel Agie-inspektion

Monter skabelonen Classic 2S på den aktive opspænding. Placer en DXF oven på en 10 mm referencekasse, og sæt arbejdsemnets Z-nulpunkt på toppen af den. Brug `list_features` til at finde den lukkede kæde. Send dens ID, tegningens navn, operationens navn, trådværktøjet på 0.25 mm og centrum af hullet på 3 mm til `create_agie_inspection`. Startkoordinaterne er XY i verdenskoordinater i millimeter. Operationen har ingen bearbejdningsbetingelse og kan gemmes og genåbnes.

Kald `export_agie_inspection` med navnet på den gemte operation og en ny mappe. Den sidste del af mappenavnet giver DOS-filnavnet uden filtype med store bogstaver. Den tilsvarende CLI-kommando er `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Formularen til oprettelse i desktopprogrammet findes under **Setup → Post → Agie nominal inspection**. Vælg den gemte operation for at bruge **Export Agie inspection setup**.

Importer ISO-geometrien, og behold dens SBR ved siden af SBL under scriptimporten. Opret et nyt emne, og bekræft, at der er nul arbejdstrin. Det oprettede emne i maskinens eget format har længden og bredden nul, fordi det fysiske råemnes XY er ukendt. Konturen bruger projektets emnenulpunkt. Det fysiske råemnes Z og vandringen uden angivne maskingrænser er fortsat ikke verificeret. Arbejdet vælger styringens standard for vinkelret ind- og udkørselsbevægelse. Fastholdelsen, de faktiske indkørsels- og udkørselsbaner og de effektive gnistindstillinger er fortsat ikke verificeret.

På en offline Classic 2S rapporterer den formelle kontrol af arbejdet udefineret teknologi (`Technologie: te definiëren`). Kontrol af hele emnet rapporterer også, at dets mål er for små (`Dimensions X, Y, Z: Waarde te laag`), fordi inspektionsemnet registrerer nul for sin ukendte længde og bredde.

### Simuleringsjob

`export_sim_job` skriver sim-jobbet for én opspænding til en ny eller tom `directory`; `setup` er påkrævet, når projektet har mere end én. Det er den samme eksport som [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), hvor filerne og afvisningerne er angivet. Den ændrer intet dokument.

### Værktøjsbiblioteker og maskinernes værktøjstabeller

`import_tool_library` og `export_tool_library` accepterer egne `.camtools`-filer samt Tormach PathPilot-værktøjstabeller i `.csv`-format og Hurco WinMax-biblioteker i `.TCM`-format. Angiv eventuelt `format` (`"auto"`, `"camtools"`, `"pathpilot"` eller `"hurco"`) og `units` (`"mm"` eller `"inch"`, som for styringstabeller har dokumentets enheder som standard). En Hurco `.TCM`-eksport afviser et værktøj, hvis værktøjsholder ikke angiver nogen målelængde (gauge length) (en tegnet profil, et importeret legeme, en komponentstak): eksportér et sådant værktøj til `.camtools`. Se [Værktøjer og værktøjsbiblioteker](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) for felttilknytning og afvisninger.

### Værktøjskomponenter og sammensatte enheder

Et værktøj med vendeskær kan opbygges af komponenter: en værktøjsholder eller adapter, et fræserlegeme med sæder til skæreplatter og en skæreplatte. `list_tool_components` viser de indbyggede komponenter, dit komponentbibliotek og dokumentets komponenter. Med `compatible_with` beholdes kun de komponenter, der passer til en given komponent, for eksempel de fræserlegemer, der kan tage en bestemt skæreplatte. `set_tool_assembly` stabler dokumentkomponenter på et værktøj, og værktøjets diameter, hjørneradius og holderlegeme følger af stablen. `get_tool_assembly` læser stablen tilbage. `upsert_tool_component` redigerer en delt komponent, og hvert værktøj, der er bygget med den, ændres i det samme fortryd-trin. `set_tool_component_mesh` giver en komponent dens legeme fra en STEP-, STL- eller OBJ-fil, placeret efter komponentens monteringskoordinatsystem på samme måde, som en spindel eller et drejebænkslegeme placeres. `edit_user_holder` redigerer en værktøjsholder ud fra dens form (konus, spændedel, boring, målelængde (gauge length), næse og største diameter), ligesom holderformularen gør, i ét fortryd-trin. `sync_tool_component` henter bibliotekets kopi af en komponent ind i dokumentet. `save_library_component` og `delete_library_component` ændrer din komponentbiblioteksfil. Det er filredigeringer, som ikke kan fortrydes. Indbyggede komponenter er skrivebeskyttede.

### Generering i baggrunden og annullering

I **Headless**-tilstand (`camcraft-cli mcp`) kører `generate` på en arbejdstråd i baggrunden (én operation ad gangen i programrækkefølge for `generate {}` uden navne, idet operationer, der allerede er aktuelle eller blev fjernet, før turen kom til dem, springes over). Tilsluttet tilstand (`--connect`) er fortsat synkron.

En afvist operation stopper ikke en `generate` uden navne: alle senere operationer genereres stadig, og hver generering er et reelt trin, der kan fortrydes, ligesom i appen. Kaldet svarer derefter med en fejl, der nævner hver afvist operation, én linje for hver i programrækkefølge, og en sidste linje `generated: A, B` med de operationer, det genererede. En `generate` med navne regenererer de operationer, den nævner, uanset deres tilstand. `cam.generate()` i et script fungerer på samme måde. For at genopbygge alle operationer, aktuelle eller ej, se [Regenerer alle](@/guide/automate/mcp-regenerate-all.md).

Mens en headless `generate`-worker kører:

- Andre kald besvares straks på sessionstråden, så JSON-RPC-svar kan ankomme i en anden rækkefølge end anmodningerne (de matches via `id`).
- `get_job` læser straks det aktive dokument og rapporterer operationens aktuelle status (`"never"` eller `"stale"`), indtil workeren er færdig og lægger banen ind i dokumentet (`"ok"`).
- `save_project` svarer straks og skriver dokumentet, som det står i øjeblikket, uden den værktøjsbane, der endnu ikke er lagt ind (de normale regler for skrivebeskyttede og forældede filer med `overwrite` gælder stadig).
- Et nyt `generate`-kald afvises, mens en worker er aktiv, også mens en annulleret worker stadig er ved at stoppe (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` og `new_document` afvises, mens en worker kører (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Det er tilladt at redigere eller fortryde måloperationen, mens dens worker kører, men når workeren er færdig, kontrollerer CamCraft, at operationen og den cachelagrede bane stadig svarer til det, der blev klargjort; hvis de er ændret, kasseres resultatet, og `generate` svarer med en fejl (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Hvis måloperationen slettes, mens dens worker kører (`delete_operation`, en `undo` af dens tilføjelse eller en omdøbning), stopper genereringen. Det kald, der fjernede den, svarer først. Derefter svarer `generate` straks med en fejl (`generate: <name> - stopped: the operation was deleted or renamed while it generated`) med en linje `not generated: A, B` for de operationer i køen, som den efterlader. Workeren annulleres som beskrevet nedenfor og frigiver sin plads, når den når sit næste annulleringspunkt.
- Hvis JSON-RPC-notifikationen `notifications/cancelled` sendes med `{ "requestId": <id> }`, annulleres en tilsvarende headless `generate`: de resterende operationer i køen ryddes, der sendes intet svar på notifikationen eller på det annullerede anmodnings-id, og ethvert igangværende resultat kasseres, uden at dokumentet eller fortrydelseshistorikken berøres. Understøttede generatorer kontrollerer kooperativt for annullering for at stoppe tidligt og frigive worker-pladsen: 3D-lommens niveaustige og vandlinjeringene ved hvert Z-niveau, rasterfamilien (Parallel, Scallop, Blend og Swarf) ved dens næste linje, Morph-loftet ved dets næste niveau, Pencil- og Corner-gennemløbene ved deres næste kant eller forløb, verifikatorens kontrol af skaft og værktøjsholder ved hver snithøjde samt start- og efter-rest-grænserne i et genereringsjob. En annulleret generator returnerer ingen værktøjsbane. Andre gennemløb afslutter deres aktuelle trin, før pladsen frigives, så et nyt `generate`-kald kan blive afvist et stykke tid. Ved EOF på standardinput venter serveren på, at en aktiv worker, der ikke er annulleret, bliver færdig og skriver sit svar, før serveren afslutter.

### Nesting på plader

`nest_sheet` lægger 2D-maskindele ud på rektangulære plader og svarer med layoutet som et tilstandsløst forslag: placeringerne på hver plade, antallene og udnyttelsesgraden samt de maskindele, der ikke er placeret, med løserens begrundelse. Hver placering angiver `tx`, `ty`, `angle_deg` og `mirrored`. Anvend dem i denne rækkefølge: spejl X (`x` til `-x`), når `mirrored` er sat, drej derefter mod uret om nulpunktet for maskindelens koordinater med `angle_deg`, og flyt derefter med `tx` og `ty`. For en spejlet maskindel ved 90 eller 270 grader giver en anden rækkefølge en anden position.

## Eksempel på en session

Hvert kald er et `tools/call`; svarene nedenfor er forkortet.

1. `import_model { "path": "bracket.step" }` - modellen føjes til dokumentet.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - råemne til den aktive opspænding. En boks eller cylinder beholder placeringen af opspændingens boks- eller cylinderråemne (for eksempel efter `fit_stock`); angiv `origin` ([x, y, z], mm) for at placere det. En opspænding, der endnu ikke har et råemne, eller som har et råemne fra en model, starter i koordinatsystemets nulpunkt. Et råemne fra en model ligger på sin model og afviser `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - værktøjet føjes til dokumentet.
4. `list_operation_types {}`, derefter `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - en operation, der er udfyldt med typens standardværdier. Den er endnu ikke genereret.
5. `generate {}` - værktøjsbaner for alle operationer, der ikke er opdaterede.
6. `verify {}` - fund for hver operation og spærren for postprocessering på programniveau; `"ok"` er kun sand, når der ville blive skrevet en postprocesseret fil.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - navnene på de skrevne filer eller begrundelserne for afvisningen.
8. `undo {}` - tager den seneste ændring tilbage, hvis resultatet ikke er det, du ønskede.

## Panelet AI Chat

Vinduet har et dokbart panel, hvor du kan tale med en AI-model uden at forlade appen. Åbn det fra **View > Panels > AI Chat**; det åbnes ved siden af Properties. Det kalder de samme MCP-værktøjer som en ekstern agent, så hver redigering er en kommando, der kan fortrydes, med de samme kontroller.

Det tilbyder panelet:

- **Provider** og **Model**. Udbyderne er Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON og Local Q&A (Read-Only). **Choose model** viser udbyderens modeller. Linjerne under den fortæller, hvor udbyderen kører, og hvad modellen kan.
- **Offline only** afviser alle cloud-forudindstillinger, før noget sendes.
- **Attach selection** sender dit aktuelle valg med prompten. Den er slået fra, indtil du markerer den. **Attach screenshot** er deaktiveret: panelet oplyser, at skærmbillede af visningsporten ikke er tilgængeligt.
- Et **Prompt**-felt med **Send** og **Cancel**. Hvert værktøj, som modellen kalder, vises som et kort med dets status.
- En model med værktøjer kører de fleste af dem direkte, men spørger først ved et værktøj, der postprocesserer, sletter noget (hvert `delete_`-værktøj), erstatter dokumentet, læser eller skriver en fil (ethvert kald med en `path` eller `output`) eller ændrer maskinen, postprocessoren, trunnionen, pladejobbet, tilstanden med maskindel i spindlen eller klassificeringen af emneopspændingen. Eksempler: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** og **load_machine**. En lokal model uden værktøjer og **Local Prompt-JSON** spørger før hvert værktøj, der ændrer dokumentet. **Local Q&A (Read-Only)** kører ingen værktøjer og viser et banner. En forespørgsel viser **Confirmation required**, værktøjet og dets argumenter med **Allow** og **Deny**. Deny fortæller modellen, at brugeren afviste.
- **Undo Turn** tilbagefører alle ændringerne fra én chatrunde med ét klik. Den er deaktiveret og afviser, når du først har foretaget en senere redigering i hånden.

Det indbyggede desktoppanel opretter forbindelse til cloududbyderne og til lokal Ollama. Nøgler hentes i første række fra miljøvariabler og ellers fra operativsystemets nøglering via **Set API key...** i panelet. Alle lokale forudindstillinger i panelet bruger Ollama, og panelet har intet felt til et endpoint. Se [Brug AI med CamCraft](@/guide/automate/ai.md) om opsætning af udbydere, eksterne klienter, aktuelle begrænsninger og fire gennemarbejdede CAM-opgaver.

## Fortryd og annuller fortryd

Hvert værktøj, der ændrer noget, udgør ét fortrydelsestrin, og `undo` / `redo` gennemløber den samme historik som Ctrl+Z / Ctrl+Y. I tilknyttet tilstand er det det åbne vindues historik, så du kan fortryde en agents trin i hånden, og agenten kan fortryde dine.

## Afvisninger

Et værktøj, der ikke kan gøre det, det blev bedt om, svarer med en fejl, der nævner værktøjet og årsagen, for eksempel `edit_operation: ...`, og dokumentet er uændret. Et argument, som værktøjet ikke kender, afvises i stedet for at blive ignoreret, så en tastefejl aldrig kan læses som "done" (udført). De samme årsager, som vinduet angiver, gælder: se [Sådan læser du en afvisning](@/guide/reference/refusals.md). En uventet intern fejl opfanges og rapporteres som en afvisning; den afslutter ikke sessionen.

`save_project` oven i den senest åbnede eller gemte fil afvises, når den pågældende fil på disken er ændret, efter at sessionen åbnede eller gemte den. For eksempel har et andet CamCraft-vindue, en `git pull` eller en kollega i en delt mappe skrevet den. Fejlen nævner filen. Gem til en anden sti, eller kald værktøjet igen med `overwrite: true` for at erstatte filen. I vinduet viser Save en forespørgsel i det samme tilfælde.

Nogle redigeringer lykkes med et `warning`-felt på øverste niveau i stedet for en afvisning. For en **2D Pocket** medtager `add_operation`, `edit_operation`, `set_tool` og `set_operation_area` `"warning"`, når værktøjet ikke har nogen position inden for præcis det område, som `generate` vil tage snit i (efter at værktøjsradius og `stock_to_leave` er trukket fra), som en advarsel om, at `generate` vil afvise den som smallere end værktøjet. Derimod bliver en `edit_operation` af en **Slot**, som ændrer `width`, `stock_to_leave` eller `floor_radius`, så værktøjet er bredere end `width - 2 * stock_to_leave`, afvist direkte, og dokumentet forbliver uændret.

## Sikkerhed

En agent er underlagt de samme regler som dig. `verify` rapporterer, hvad der ville blokere for postprocesseringen, og `post` afviser med sine begrundelser, når en operation er forældet, en operations egne kontroller har fundet noget usikkert, simuleringen finder et uønsket indsnit (gouge), eller en maskingrænse er overskredet. En agent kan på ingen måde springe disse kontroller over. Et postprocesseret program skal stadig afprøves på den sædvanlige måde: gennemse det i G-code-fremviseren, og afprøv det på maskinen (luftsnit, enkeltblok, nedsat tilspændings-override), før du skærer i materiale. Se [Postprocessering](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Første kontrol

Kontrollér først klientens CamCraft-serverstatus og værktøjsliste. Visning af værktøjslisten (`tools/list`) kræver ingen modelanmodning og intet betalt kald til en udbyder. Hvis du bruger en agentprompt, kan dens udbyder fakturere den samtale:

> Brug kun CamCraft-serveren. Vis dens værktøjer, og kald derefter `list_operation_types` med `{}`. Rapportér de tilgængelige operationstyper. Du må ikke importere, redigere, generere, gemme eller postprocessere noget.

Succes betyder en værktøjsliste, der ikke er tom, og et resultat med operationstyper, parametre og standardværdier, ikke blot at modellen siger, at den har oprettet forbindelse. I tilknyttet tilstand skal du også kalde `get_job` og sammenligne dets opspænding med det åbne vindue. Dette læser kun og ændrer intet. I headless-tilstand er et tomt, uafhængigt job normalt. Ingen af kontrollerne beviser, at et bearbejdningsprogram er sikkert. Hvis det mislykkes, skal du læse [Fejlfinding af forbindelsen](#connection-diagnostics), før du beder om nogen redigering.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
