+++
title = "AI-agenter (MCP)"
description = "La en AI-agent styre CamCraft: oppsett, kjøremoduser, verktøy, angring og sikkerhet."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

CamCraft har en [Model Context Protocol](https://modelcontextprotocol.io)-server (MCP). En AI-agent som er koblet til den, kan bygge opp en jobb på samme måte som du ville gjort i vinduet: importere en modell, angi emnet, legge til verktøy og operasjoner, generere verktøybaner, verifisere dem, postprosessere NC-programmet og angre det den har gjort. Hver endring en agent gjør, kjører den samme angrebare kommandoen som vinduet bruker, slik at kontrollene og angreloggen oppfører seg helt likt.

## Starte serveren

Serveren er en del av kommandolinjeverktøyet:

```
camcraft-cli mcp
```

Den bruker JSON-RPC 2.0 over standard inndata og utdata, én melding per linje (MCPs stdio-transport), så ingenting annet skrives noen gang til stdout. Vanligvis kjører du den ikke manuelt: en MCP-klient starter den som en underprosess og kommuniserer med den.

### Kjøremoduser

| Modus | Start | Hva agenten styrer |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Ett dokument som serveren holder i minnet. Ikke noe vindu. |
| **Koblet til den åpne appen** | Start appen med `camcraft-ui --mcp-port <port>` (eller angi `CAMCRAFT_MCP_PORT`), deretter kjører klienten `camcraft-cli mcp --connect 127.0.0.1:<port>` | Dokumentet i det åpne vinduet, direkte: du ser agenten arbeide, og trinnene dens havner i vinduets angrelogg. |

Tilkoblet modus er av med mindre du ber om den. Appen lytter bare på tilbakekoblingsadressen (127.0.0.1), betjener én klient om gangen og kobler som standard fra en klient som ikke sender noen fullstendig linje på 300 sekunder. En aktiv `--mcp-port`-økt viker også etter 30 minutter (eller etter `--mcp-idle-timeout` når det er lengre) hvis en annen klient venter på å koble til. En klient i kø som sendte en melding før en ren lukking, regnes fortsatt som ventende, fordi TCP ikke kan skille en ren lukking fra en halvlukking av skrivesiden som venter på svar. Port `0` velger en ledig port.

Angi `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` for et lengre tidsvindu for inaktivitet. `CAMCRAFT_MCP_IDLE_TIMEOUT` gir den samme verdien; alternativet har forrang. Bruk ikke-negative hele sekunder som får plass i et 64-biters heltall uten fortegn. `0` slår av utløp ved inaktivitet, også etter autentisering på UI-koblingen, og slår av grensen på 30 minutter for når en økt viker. En tom miljøvariabel gir standardverdien. En ugyldig verdi stopper oppstarten med en navngitt feil. UI-koblingen krever fortsatt en gyldig hello innen fem sekunder. Linjegrenser, eierskap for én klient og avslutning er uendret. Angi dette alternativet på appen, ikke på stdio-broen. Broen kobler ikke til på nytt automatisk når appen lukker en tilkobling.

<a id="setting-up-an-mcp-client"></a>

### Sette opp en MCP-klient

Bruk en **lokal stdio**-server i klienten. Klienten starter `camcraft-cli`; ikke skriv inn appens TCP-adresse som en HTTP- eller SSE-URL. Tilkoblet modus bruker fortsatt CLI-en som stdio-bro.

Disse instruksjonene er kontrollert mot CamCraft-kildekoden etter v0.26.0 og den lenkede klientdokumentasjonen. Menyene i klientene kan endre seg.

#### Finne den installerte programfilen

Bruk den fullstendige stien, ikke en ren kommando som avhenger av klientens PATH. Behold hele installasjonen, inkludert ressursfilene.

| OS og installasjon | CLI-sti | Appsti for tilkoblet modus |
|---|---|---|
| macOS, appen flyttet til `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows-installasjonsprogram, standardmappe per bruker | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Portabel zip for Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB eller RPM | `/usr/lib/camcraft/camcraft-cli` (har også et omslag i `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (har også et omslag i `/usr/bin/camcraft`) |
| Linux-tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

På macOS endrer en annen plassering av appen prefikset. Windows-installasjonsprogrammet installerer som standard per bruker. Modusen **all users** foreslår i stedet `%ProgramFiles%\camcraft`. Begge mappene kan endres. Bruk den faktiske mappen fra målet til snarveien. Utvid `%LOCALAPPDATA%` eller `%ProgramFiles%` til den fullstendige stien før du setter den inn i en klientoppføring; disse forkortelsene i tabellen er ikke variabler som kan brukes på tvers av klienter. Et portabelt arkiv kan pakkes ut hvor som helst. For AppImage, Flatpak eller Snap bruker du pakkens egen startmekanisme; ikke gå ut fra at den interne programfilen har samme sti som i tarballen.

Mappene for Windows og Linux må ha `assets/posts` og `assets/machines` ved siden av programfilen. macOS-pakken har dem under `Contents/Resources/assets`. Symbolske lenker til den installerte programfilen støttes fra og med v0.25.0. En **kopi** av binærfilen alene er ikke en installasjon: den finner ikke disse ressursfilene. Ikke flytt den ut av mappen.

Eksemplene nedenfor bruker macOS-stien. Erstatt den med din egen installasjonssti før bruk. I JSON må du escape omvendte skråstreker i Windows, for eksempel `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. I TOML trenger en bokstavelig streng som `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` ikke doble omvendte skråstreker. Ikke sett skallanførselstegn inne i en kommandoverdi i JSON eller TOML.

#### Velge headless eller tilkoblet

| Klient | Headless-konfigurasjon | Tilkoblet konfigurasjon |
|---|---|---|
| Claude Code | `claude mcp add` med siste argument `mcp`, vist nedenfor | Samme kommando med `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | Samme oppføring med `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | Samme tabell med `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` stdio-JSON, `args: ["mcp"]` | Samme oppføring med `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

For **tilkoblet** modus starter du først den installerte appen. I Terminal på macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

På Linux setter du hele stien til den installerte appen i anførselstegn på samme måte. I Windows PowerShell bruker du anropsoperatoren og din faktiske sti, for eksempel:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

La denne appen være åpen. Bruk samme port i klientkonfigurasjonen. Koble fra andre tilkoblede klienter: appen betjener én om gangen. For port `0` leser du den valgte porten i appens logg og erstatter `7777` nedenfor. Headless-modus trenger ingen app og deler verken dokumentet eller angrehistorikken med det åpne vinduet. Hver headless-prosess har sitt eget dokument i minnet. Lagre prosjektet eksplisitt hvis du må beholde senere endringer etter at prosessen er avsluttet.

#### Claude Code

Kjør **én** av disse kommandoene i skallet ditt. Alternativene før `--` hører til Claude Code; kommandoen og argumentene etter den hører til CamCraft. Brukeromfanget lagrer oppføringen i `~/.claude.json`, på tvers av prosjekter.

Headless:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Tilkoblet:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

På Windows bruker du samme kommando med en Windows-sti til den kjørbare filen i anførselstegn. Ikke sett `&` foran den stien: det er Claude Code, ikke PowerShell, som starter filen. For å bytte modus fjerner du den gamle oppføringen med `claude mcp remove --scope user camcraft` og legger deretter til den andre formen. Start en ny Claude Code-økt. Bruk `claude mcp get camcraft` eller `/mcp` til å kontrollere tilkoblingsstatus og verktøytillatelser. Se [MCP-referansen for Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Åpne **Settings > Developer > Edit Config**. Flett oppføringen `camcraft` inn i det eksisterende objektet `mcpServers`; behold de andre serverne dine.

| Operativsystem | Konfigurasjonsfil |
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

Tilkoblet, etter at lytteren i appen er startet:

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

Lagre, avslutt Claude Desktop helt, og åpne programmet igjen. Se etter CamCraft-verktøyene under **Connectors**. CamCraft selv trenger ingen omslutter med Node.js eller `npx`. Se den offisielle [veiledningen for oppsett av lokal server](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Flett **én** tabell inn i `~/.codex/config.toml` (eller konfigurasjonen under din egendefinerte `CODEX_HOME`). Ikke deklarer den samme tabellen to ganger. Filen `.codex/config.toml` i et klarert prosjekt kan også inneholde denne oppføringen.

Headless:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Tilkoblet:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Start en ny Codex-økt. `codex mcp list` viser registrerte servere; bruk `/mcp` i terminalklienten til å se tilgjengelige verktøy. Se [MCP-referansen for Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Bruk `.cursor/mcp.json` i prosjektet, eller `~/.cursor/mcp.json` for alle prosjekter på denne datamaskinen. Flett serveren inn i det eksisterende objektet. Dette er lokale innstillinger for editor/CLI, ikke et oppsett for en driftet Cloud Agent.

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

Tilkoblet:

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

Lagre filen. Kontroller serveren i MCP-innstillingene i Cursor, aktiver den og koble den til på nytt om nødvendig. La godkjenning av verktøy være aktivert under den første kontrollen. Se [MCP-referansen for Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Feilsøking av tilkoblingen

| Symptom | Kontroll og tiltak |
|---|---|
| Den kjørbare filen blir ikke funnet, `ENOENT`, eller prosessen starter ikke | Kontroller hele stien fra klientens miljø. Behold mellomrom inne i én kommandostreng. Bruk `camcraft-cli.exe` på Windows. PATH i en terminal kan være forskjellig fra PATH i en skrivebordsklient. |
| `no posts folder found` eller `no machines folder found` | Gjenopprett den komplette pakken. Bruk den installerte kjørbare filen eller en symbolsk lenke, ikke en kopiert binærfil. En vellykket verktøyliste beviser ikke i seg selv at postprosessorfilene er til stede. |
| `camcraft-cli: mcp --connect ...` melder at tilkoblingen ble avvist | Start appen med `--mcp-port 7777` først. Bruk samme port. Ikke konfigurer HTTP/SSE. |
| Tilkoblet klient venter eller kobles fra | Koble fra den andre klienten. Koble til på nytt etter tidsavbruddet på fem minutter uten aktivitet. Kontroller appens logg og klientens MCP-logg. |
| Ingen verktøy etter en endring i konfigurasjonen | Kontroller JSON/TOML-syntaksen, start klienten på nytt eller koble den til igjen, og kontroller serverstatusen og tillatelsene i klienten. |
| Et verktøy avviser en filsti | Les årsaken som oppgis. Bruk en absolutt sti på datamaskinen som kjører serveren. Kontroller tilgangen og verktøyets begrensninger. I tilkoblet modus nekter `open_project` og `new_document` å erstatte det åpne dokumentet; bruk File > Open eller File > New i appen. Ikke svekk et avslag for å få en test til å bestå. |

## Hva en agent kan gjøre

Den vanlige arbeidsflyten er `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Serverens svar på klientens første melding sier det samme, og `get_job` returnerer hele dokumentet når som helst. Den gjeldende, autoritative verktøylisten er det klientens kall til `tools/list` returnerer; gruppene nedenfor er verktøyene i gjeldende `main`.

| Område | Verktøy |
|---|---|
| Dokument og historikk | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Hjelp | `list_tips` |
| Modeller, modellgrupper og delte geometrier | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF- og SVG-profiler | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Graveringstekst | `insert_text` |
| Hurtigoperasjoner (former ut fra dimensjoner) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Tekst med konturskrift (lukkede former) | `insert_outline_text` |
| Oppspenninger og nullpunktsforflytninger | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Fiksturer og emneoppspenning | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Verktøy og verktøyholdere | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materialer og skjæredata | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Oppspenningsark | `export_setup_sheet_pdf` |
| Simuleringsjobb | `export_sim_job` |
| Verktøykropper og verktøynumre | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Verktøykomponenter og sammenstillinger | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operasjoner | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Mønstermapper | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Hullmønstre fra tall (uten modell) | `add_hole_pattern` |
| Nesting på plate (tilstandsløs utlegging) | `nest_sheet` |
| Ett valgt hull inn i eller ut av en hulliste | `add_picked_hole`, `remove_picked_hole` |
| Skråstilt plan (3+2) for en plan operasjon, fra én valgt plan flate | `set_tilt_from_face` |
| Valg av geometri | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generere, verifisere, postprosessere | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Nominell Agie-inspeksjon | `create_agie_inspection`, `export_agie_inspection` |
| Import av målinger fra touch-probe | `import_probe_results` |

Verktøyene for dokumentfaner virker bare i et tilkoblet, kjørende vindu. `list_documents` returnerer stabile ID-er og angir den aktive fanen. `activate_document` og `close_document` avviser kallet mens en postprosessering kjører eller stopper. Andre MCP-verktøy virker på den aktive fanen; fanebytter i det grafiske grensesnittet meddeles ikke til agenten. Parkert arbeid venter til fanen det hører til, er aktiv igjen.

En delt geometri er en navngitt utvalgsliste som operasjoner skal kunne dele; operasjoner kan ikke kobles til en slik ennå. `create_shared_geometry` tar `picks` (ID-er fra `list_features` på modeller av deler eller på DXF-profiler; eksakte gjentakelser fjernes) og en valgfri etikett, og gir geometrien en stabil nøkkel av typen `GeometryN`. Verktøyene for å gi nytt navn og slette tar nøkkelen eller etiketten. Å gi nytt navn beholder nøkkelen og valgene; sletting berører ingen modell, og angring henter valgene tilbake. Hver endring er ett angretrinn, og et ugyldig valg, en tom eller allerede brukt etikett eller et ukjent navn avvises med en melding som navngir det, uten at noe endres. `list_shared_geometries` er skrivebeskyttet. De delte geometriene lagres i prosjektfilen; et prosjekt som inneholder en slik, kan ikke åpnes av en eldre versjon av programmet.

`list_tips` returnerer hjelpetipsene som data. Den er skrivebeskyttet og endrer verken dokumentet eller angrehistorikken. De samme fire tipsene finnes under **Help > Tips** i vinduet, og startsiden kan vise ett tips under de vanlige handlingene. Tipset på startsiden er skjult mens en generering, en import, AI-arbeid eller en forhåndsberegning av emnet kjører. **Don't show again** lagres i innstillingene for hver bruker, og **Help > Tips** forblir tilgjengelig og kan gjenopprette tipset på startsiden. **Show me** åpner siden i veiledningen som hører til et tips.

`finish_setup_guide` lager en ny oppspenning i ett kall. Det valgfrie argumentet `builtin` eller `path` gir oppspenningen sin egen maskin, og det valgfrie `post` (navnet på en innebygd postprosessor fra `list_posts`) gir den sin egen postprosessor; utelates `post`, følger den dokumentets postprosessor. Et kall som angir en postprosessor, spør først, slik enhver endring av postprosessoren gjør.

`list_operation_types` returnerer parameterne for hver operasjonstype, med datatyper og standardverdier; `list_tool_catalog` og `list_holder_library` returnerer de innebygde verktøyene og verktøyholderne som en agent kan legge til. `list_tool_catalog` tar et filter: `kind` (for eksempel `"drill"`), et område `min_diameter` / `max_diameter` i mm, `query` (tekst i navnet) og `compact: true` for korte rader. Hele katalogen er for lang for grensen for svarlengde i AI-chatpanelet.

`import_model` svarer med `source`, `path` og `sha256` for filen som modellen er koblet til, både ved første import og ved en oppdatering. Den godtar SolidCraft-filer av typen `.sc` og `.solidcraft`. En oppdatering gir også `changes`, gjør operasjonene for modellen utdaterte, og verken genererer eller postprosesserer. `set_model_link` hører til kjernesettet av verktøy som AI Chat-panelet sender til en lokal modell.

`turn_part` roterer delene i en oppspenning slik rotasjonsradene på siden Setups gjør. `deg` er tre vinkler om X, Y og Z: delene roteres **til** disse vinklene, regnet fra slik de er modellert, eller, med `by: true`, **med** disse vinklene fra der de står nå. `pivot` holder enten delens punkt i WCS-origo på plass (`wcs_origin`, standard) eller holder sentrum av delenes avgrensning på plass (`part_centre`). `setup` angir oppspenningen; uten den brukes den aktive oppspenningen. Ett kall er ett angretrinn. Kallet avvises med en melding som navngir feilen ved ukjent oppspenning, en `deg` som ikke er tre tall, en annen pivot, en oppspenning uten noen del og en rotasjon som ikke endrer noe.

`add_operation` og `edit_operation` tar `rest.source` med hvilket som helst av de to ordene som `list_operation_types` lister opp, `entered_tool` eller `previous_operations`. En nøkkel som restgruppen ikke har, for eksempel `rest.previous_tool`, avvises fortsatt med en melding som navngir den.

For en `Drill`-operasjon er `top_z` R-planet i boresyklusene (der hurtiggangsbevegelsen stopper og bevegelsen med mating starter, ikke hullets munning). En ny `Drill` setter `top_z` som standard til 2 mm over toppen av modellen (eller 2 mm over toppen av emnet for `add_hole_pattern`). Settes `top_z` på toppen av et hull, blir det likevel generert og postprosessert, med merknaden `R plane on hole top:`.

For en `Contour`-operasjon tar `add_operation` og `edit_operation` de valgfrie `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, standardverdier `0.25`, `1`, `0`) og `finish_feed` (positiv, mm/min). Sendes `"finish": {}`, aktiveres sekvensen med standardverdiene, `"finish": null` fjerner den, `"finish_feed": null` fjerner den overstyrte matingen slik at finbearbeidingspasseringene og fjærpasseringene arver `feed`, og utelates en av nøklene, beholdes den gjeldende verdien.

`add_accessory` tar `preset` for en myk bakke, én av de ni standardstørrelsene (se [Emneoppspenning](@/guide/set-up/workholding.md)). `add_accessory` og `set_accessory` tar `bolt_centres`, `screw` og `material` for en myk bakke; `null` fjerner boltsentrene eller skruen. En ukjent forhåndsinnstilling, en `preset` på en annen type tilbehør og et ukjent materiale avvises med en melding som navngir det.

### Verktøyreferanse og prompt for lokale modeller

`camcraft-cli mcp reference` skriver ut en Markdown-tabell over alle verktøy, med argumentene og den fullstendige beskrivelsen. Den leser den samme tabellen som `tools/list`, så den er aldri utdatert. `camcraft-cli mcp prompt` skriver ut en kompakt prompt for en lokal modell (for eksempel gjennom Ollama, LM Studio eller `llama-server`): arbeidsreglene, og deretter én linje per verktøy. Forhåndsinnstillingen Local Prompt-JSON i AI Chat-panelet sender de samme reglene.

### Innretting og origo

`align_part_cylinder` tar en `pick` av en sylindervegg fra `list_features`. Velg `target: "x"`, `"y"` eller `"z"` (standard Z). Valgfri `flip` snur aksen; `angle_deg` dreier den innrettede delen om den. Dette endrer innrettingen av delen, ikke WCS.

`place_setup_origin` beholder rotasjonen til WCS. Sett `source` til `model_box` eller `stock_box`, med `point: "corner"` eller `"centre"`. Bruk `source: "vertex"` med en `pick` av et hjørnepunkt for å plassere origo på et geometrielement. Begge verktøyene godtar en navngitt `setup`; hvis den utelates, brukes den aktive oppspenningen. Hver endring er ett angretrinn.

### Alternativer for postprosessoren

`get_post_options {}` leser alternativene for dokumentet. Oppgi `setup` for å lese de gjeldende alternativene og tilstanden `follows_document` for en navngitt oppspenning. `set_post_options` bruker det samme eksplisitte målet: uten `setup` endres dokumentet, selv når en annen oppspenning er aktiv. Utelatte felt beholder de nåværende verdiene sine.

For eksempel gir `set_post_options {"setup":"Finish","per_op":true}` oppspenningen Finish sine egne alternativer. `set_post_options {"setup":"Finish","follow":true}` får den til å følge dokumentet igjen. Ikke kombiner `follow: true` med alternativfelt. Alternativene omfatter `skip_stops`, `per_op`, `threading` (`g32` eller `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` og `explain`. Les `tools/list` for de godtatte verdiene.

`detect_holes` rapporterer hull som den ikke oppretter, i feltet `skipped`: les det før du antar at hvert hull ble til en operasjon. En avvist Bore (utboring) erstattes ikke stilltiende med Drill (boring). Med `model` har hvert hull en `floor` (bunn): `through`, `confirmed` eller `unresolved` (hullet munner ut i løse luften, det er ikke en bunn).

### Ekstern NC-simulering

`simulate_gcode` er tilgjengelig gjennom headless MCP over lokal stdio. Oppgi en klarert, lokal, vanlig UTF-8-fil under serverens arbeidskatalog. Kontrollen av filstien er en konvensjon for klarerte inndata. En katalogoppføring kan endres mellom kontrollen og åpningen. Filer er begrenset til 16 MiB og et tolkerbudsjett på 100,000 (hundre tusen) bevegelser. Faste sykluser teller med den estimerte utvidelsen sin før de kjøres. Send `path` og den faktiske `initial_position_mm` som `[X, Y, Z]` i arbeidskoordinatsystemet for den første bevegelsen. Bruk `tool_map` til å knytte et verktøynummer i programmet til et verktøy i dokumentet, for eksempel `{"7":"EM-0400-2FL"}`. Andre T-numre bruker dokumentets verktøynumre. Oppgi `setup` for å velge en navngitt oppspenning, eller utelat den for å bruke den aktive oppspenningen. `dialect` har `rs274` som standard. Se `tools/list` for ISO G-kode-dialektene for fresing som støttes. PICOMAX Klartext er utenfor omfanget til dette verktøyet.

Svaret inneholder antall seksjoner og bevegelser, samplet emne og avvik når oppspenningen har et mål. Funn har linjenumre fra kilden når de er tilgjengelige. Problemer og merknader som gjelder hele programmet, beskriver kontroller som ikke har noen kildelinje, eller som ikke kunne utføres. Fiksturer vurderes etter de lukkede gitternettene sine, som i `verify`, så et verktøy kan passere gjennom åpningen i en skrustikke. En fikstur uten lukket gitternett vurderes etter omsluttende boks. Rapporten lar dokumentet og de genererte operasjonene i det være urørt.

### Postprosessorskript

`list_posts {}` viser innebygde postprosessorer og brukerens `.cps`-filer. Hver rad oppgir støttede maskintyper, programenheter, filendelse og deklarerte alternativer. `select_post {"post":"Haas"}` velger dokumentets postprosessor i ett angretrinn. Oppgi en `.cps`-filbane for et egendefinert skript eller `null` for standarden.

`preview_post` kjører et skript og returnerer programteksten uten å skrive en fil. Oppgi `source` eller `path`, og en `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Utelat `sample` for å bruke operasjonene i dokumentet og maskinene som er montert for dem. Oppgi `machine` bare for et eksempel. En skriptfeil returnerer `ok: false` og feillinjen, talt fra én. `findings` gir advarslene i samme form som funnene fra `verify`.

Når programsperren eller en advarsel avviser `post` eller `preview_post`, beholder svaret teksten sin og legger til strukturert innhold: `reason` (den samme teksten) og `findings`, i samme form som funnene fra `verify`. En skrevet `post` lister opp sine egne advarsler i `findings`.

`save_post_script {"file":"my-post","source":"..."}` lagrer under `CAMCRAFT_POSTS`, eller under `camcraft/posts` i mappen for brukerdata. Oppgi et rent filnavn. Bruk `"overwrite": true` for å erstatte en eksisterende fil. Programmet som kjører, spør før det lagrer eller velger en postprosessor. Start den hodeløse serveren (`camcraft-cli mcp`) med `--allow-post-save` for å tillate lagring.

`get_readback {}` kjører postprosessoren som er montert i dokumentet, uten å skrive en fil. Den kan kontrollere ett program fra den innebygde Heidenhain Klartext-postprosessoren i et koordinatsystem som støttes. Den veiledende rapporten oppgir `verdict`, `blocks_post`, `findings` og antall utelatte funn (`more`). Hvert funn oppgir en regel, alvorlighetsgrad, programlinje eller `null`, og melding. For utdata som ikke støttes, er konklusjonen `not-checked`, og rapporten oppgir årsaken. Hvis postprosessoren avviser programmet, returnerer verktøyet den avvisningen. Svaret fra `post` inneholder en `readback`-rapport for programmet den skrev, også når en annen postprosessor brukes i stedet for den som er montert.

<a id="agie-nominal-inspection"></a>

### Nominell Agie-inspeksjon

Monter malen Classic 2S på den aktive oppspenningen. Plasser en DXF på toppen av en 10 mm referanseboks, og sett arbeidsstykkets Z-origo på toppen av den. Bruk `list_features` til å identifisere den lukkede kjeden. Send ID-en til kjeden, tegningsnavnet, operasjonsnavnet, 0.25 mm trådverktøy og senteret i 3 mm-hullet til `create_agie_inspection`. Startkoordinatene er XY i verdenskoordinater i millimeter. Operasjonen har ingen bearbeidingsbetingelse og kan lagres og åpnes igjen.

Kall `export_agie_inspection` med navnet på den lagrede operasjonen og en ny katalog. Det siste leddet i katalognavnet gir filnavnstammen i DOS-format med store bokstaver. Tilsvarende CLI-kommando er `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Skjemaet for oppretting i skrivebordsprogrammet ligger under **Setup → Post → Agie nominal inspection**. Velg den lagrede operasjonen for å bruke **Export Agie inspection setup**.

Importer ISO-geometrien, og behold SBR-filen ved siden av SBL-filen under skriptimporten. Opprett et nytt arbeidsstykke, og bekreft at det har null arbeidstrinn. Det native arbeidsstykket har null lengde og bredde fordi XY for det fysiske emnet er ukjent. Konturen bruker prosjektets arbeidsnullpunkt. Z for det fysiske emnet og vandring uten oppgitte maskingrenser er fortsatt ikke verifisert. Jobben velger styringens standard for vinkelrett innføring. Fastspenningen, de faktiske banene for innkjøring og utkjøring og de gjeldende erosjonsinnstillingene er fortsatt ikke verifisert.

På den frakoblede Classic 2S rapporterer den formelle kontrollen av jobben udefinert teknologi (`Technologie: te definiëren`). Kontroll av hele arbeidsstykket rapporterer også at dimensjonene er for små (`Dimensions X, Y, Z: Waarde te laag`), fordi inspeksjonsstykket registrerer null for den ukjente lengden og bredden.

### Simuleringsjobb

`export_sim_job` skriver simuleringsjobben for én oppspenning til en ny eller tom `directory`; `setup` kreves når prosjektet har mer enn én. Det er den samme eksporten som [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), der filene og avvisningene er oppført. Den endrer ikke noe dokument.

### Verktøybibliotek og maskinens verktøytabeller

`import_tool_library` og `export_tool_library` godtar native `.camtools`-filer i tillegg til Tormach PathPilot-verktøytabeller i `.csv`-format og Hurco WinMax `.TCM`-bibliotek. Send valgfritt `format` (`"auto"`, `"camtools"`, `"pathpilot"` eller `"hurco"`) og `units` (`"mm"` eller `"inch"`, med dokumentenhetene som standard for styringstabeller). En Hurco `.TCM`-eksport avviser et verktøy med en holder som ikke angir noen målelengde (en tegnet profil, en importert kropp, en komponentstabel): eksporter et slikt verktøy til `.camtools`. Se [Verktøy og verktøybibliotek](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) for feltkobling og avvisninger.

### Verktøykomponenter og sammenstillinger

Et verktøy med vendeskjær kan bygges av komponenter: en holder eller adapter, en verktøykropp med skjærseter og et vendeskjær. `list_tool_components` viser de innebygde komponentene, komponentbiblioteket ditt og komponentene i dokumentet. Med `compatible_with` beholder den bare komponentene som passer til en gitt komponent, for eksempel verktøykroppene som tar et vendeskjær. `set_tool_assembly` stabler dokumentkomponenter på et verktøy, og verktøyets diameter, hjørneradius og holderkropp følger av stabelen. `get_tool_assembly` leser stabelen tilbake. `upsert_tool_component` redigerer en delt komponent, og hvert verktøy som er bygd av den, endres i samme angretrinn. `set_tool_component_mesh` gir en komponent kroppen sin fra en STEP-, STL- eller OBJ-fil, plassert etter monteringsrammen sin, på samme måte som for en spindel eller en dreiebenkkropp. `edit_user_holder` redigerer en holder etter formen (konisk feste, klemme, boring, gauge-lengde, nese og største diameter), slik holderskjemaet gjør, i ett angretrinn. `sync_tool_component` henter bibliotekskopien av en komponent inn i dokumentet. `save_library_component` og `delete_library_component` endrer komponentbibliotekfilen din. Dette er filredigeringer og kan ikke angres. Innebygde komponenter er skrivebeskyttet.

### Generering i bakgrunnen og avbrytelse

I **Headless**-modus (`camcraft-cli mcp`) kjører `generate` på en arbeidertråd i bakgrunnen (én operasjon om gangen i programrekkefølge for `generate {}` uten navn, og operasjoner som allerede er oppdaterte eller ble fjernet før det ble deres tur, hoppes over). Tilkoblet modus (`--connect`) er fortsatt synkron.

En avvist operasjon stopper ikke en `generate` uten navn: hver senere operasjon genereres likevel, og hver generering er et reelt trinn som kan angres, slik som i programmet. Kallet svarer da med en feil som oppgir navnet på hver avviste operasjon, én linje for hver i programrekkefølge, og en siste linje `generated: A, B` med operasjonene som det faktisk genererte. En `generate` med navn genererer operasjonene den navngir på nytt, uansett tilstanden deres. `cam.generate()` i et skript virker på samme måte. For å bygge opp hver operasjon på nytt, enten den er oppdatert eller ikke, se [Generer alle på nytt](@/guide/automate/mcp-regenerate-all.md).

Mens en hodeløs `generate`-arbeider kjører:

- Andre kall svarer umiddelbart på sesjonstråden, så JSON-RPC-svar kan komme i en annen rekkefølge enn forespørslene (de kobles sammen med `id`).
- `get_job` leser det aktive dokumentet umiddelbart og rapporterer operasjonens nåværende status (`"never"` eller `"stale"`) til arbeideren er ferdig og legger inn banen (`"ok"`).
- `save_project` svarer umiddelbart og skriver dokumentet slik det står nå, uten verktøybanen som ennå ikke er lagt inn (de vanlige `overwrite`-reglene for skrivebeskyttede og foreldede filer gjelder fortsatt).
- En ny `generate` avvises mens en arbeidertråd er aktiv, også mens en avbrutt arbeidertråd fortsatt holder på å stoppe (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` og `new_document` avvises mens en arbeidertråd kjører (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Det er tillatt å redigere eller angre måloperasjonen mens arbeidertråden for den kjører, men når arbeidertråden er ferdig, kontrollerer CamCraft at operasjonen og den bufrede banen fortsatt samsvarer med det som ble klargjort. Hvis de er endret, forkastes resultatet, og `generate` svarer med en feil (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Hvis måloperasjonen slettes mens arbeidertråden for den kjører (`delete_operation`, en `undo` av at den ble lagt til, eller en omdøping), stopper genereringen. Kallet som fjernet den, svarer først. Deretter svarer `generate` umiddelbart med en feil (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), med en linje `not generated: A, B` for operasjonene i køen som den ikke rekker å generere. Arbeidertråden avbrytes som beskrevet nedenfor og frigjør plassen sin når den når sitt neste avbruddspunkt.
- Å sende JSON-RPC-varselet `notifications/cancelled` med `{ "requestId": <id> }` avbryter en samsvarende hodeløs `generate`: gjenværende operasjoner i køen fjernes, det sendes ikke noe svar på varselet eller på den avbrutte forespørsels-ID-en, og eventuelle resultater som er under arbeid, forkastes uten å berøre dokumentet eller angreloggen. Generatorer som støtter det, sjekker selv for avbrudd underveis, slik at de kan stoppe tidlig og frigjøre arbeidertrådens plass: lommestigen i 3D Pocket og waterline-ringene på hvert Z-nivå, rasterfamilien (Parallel, Scallop, Blend og Swarf) ved neste linje, Morph-loftet ved neste nivå, Pencil- og Corner-passeringene ved neste kant eller strekning, verifikatorens kontroll av skaft og verktøyholder ved hver snitthøyde, og ved start- og etterrestgrensene i en genereringsjobb. En avbrutt generator returnerer ingen verktøybane. Andre passeringer fullfører det gjeldende trinnet før de frigjør plassen, så en ny `generate` kan bli avvist en stund. Ved EOF på standard inndata venter serveren på at en aktiv arbeidertråd som ikke er avbrutt, blir ferdig og skriver svaret sitt, før serveren avsluttes.

### Nesting på plater

`nest_sheet` legger ut 2D-deler på rektangulære plater og svarer med utlegget som et tilstandsløst forslag: plasseringene på hver plate, antallene og utnyttelsesgraden, og delene som ikke ble plassert, med løserens begrunnelse. Hver plassering angir `tx`, `ty`, `angle_deg` og `mirrored`. Bruk dem i denne rekkefølgen: speil X (`x` til `-x`) når `mirrored` er satt, roter deretter mot klokken om origo for delens koordinater med `angle_deg`, og flytt så med `tx` og `ty`. For en speilet del ved 90 eller 270 grader gir en annen rekkefølge en annen posisjon.

## Eksempel på en økt

Hvert kall er et `tools/call`; svarene nedenfor er forkortet.

1. `import_model { "path": "bracket.step" }` - modellen legges til i dokumentet.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - emne for den aktive oppspenningen. En boks eller sylinder beholder plasseringen til oppspenningens boks- eller sylinderemne (for eksempel etter `fit_stock`); oppgi `origin` ([x, y, z], mm) for å plassere det. En oppspenning som ennå ikke har noe emne, eller som har et emne fra en modell, starter i origo. Et emne fra en modell ligger på modellen sin og avviser `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - verktøyet legges til i dokumentet.
4. `list_operation_types {}`, deretter `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - en operasjon som opprettes med standardverdiene for typen. Den er ikke generert ennå.
5. `generate {}` - verktøybaner for alle operasjoner som ikke er oppdatert.
6. `verify {}` - funn for hver operasjon og postsperren for hele programmet; `"ok"` er sann bare når postprosesseringen ville ha skrevet en fil.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - navnene på filene som er skrevet, eller årsakene til avvisningen.
8. `undo {}` - angrer den siste endringen hvis resultatet ikke ble slik du ønsket.

## AI Chat-panelet

Vinduet har et dokkbart panel der du kan snakke med en AI-modell uten å forlate appen. Åpne det fra **View > Panels > AI Chat**; det åpnes ved siden av Properties. Det kaller de samme MCP-verktøyene som en ekstern agent, så hver redigering er en kommando som kan angres, med de samme kontrollene.

Dette tilbyr panelet:

- **Provider** og **Model**. Leverandørene er Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON og Local Q&A (Read-Only). **Choose model** viser leverandørens modeller. Linjene under viser hvor leverandøren kjører, og hva modellen kan gjøre.
- **Offline only** avviser alle skyforhåndsinnstillinger før noe sendes.
- **Attach selection** sender det du har valgt, sammen med ledeteksten. Valget er av til du krysser det av. **Attach screenshot** er deaktivert: panelet opplyser at det ikke er mulig å ta skjermbilde av visningsområdet.
- Et **Prompt**-felt med **Send** og **Cancel**. Hvert verktøy som modellen kaller, vises som et kort med status.
- En modell med verktøy kjører de fleste av dem direkte, men spør først før et verktøy som postprosesserer, sletter noe (hvert `delete_`-verktøy), erstatter dokumentet, leser eller skriver en fil (ethvert kall med `path` eller `output`), eller endrer maskinen, postprosessoren, trunnion-bordet, platejobben, modusen for del i spindelen eller merkeverdien for emneoppspenningen. Eksempler: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** og **load_machine**. En lokal modell uten verktøy, og **Local Prompt-JSON**, spør før hvert verktøy som endrer dokumentet. **Local Q&A (Read-Only)** kjører ingen verktøy og viser et banner. En forespørsel viser **Confirmation required**, verktøyet og argumentene til det, med **Allow** og **Deny**. Deny forteller modellen at brukeren avslo.
- **Undo Turn** tilbakestiller alle endringene fra én runde i chatten med ett klikk. Den er deaktivert, og nekter, når du har gjort en senere redigering for hånd.

Det innebygde skrivebordspanelet kobler seg til skyleverandørene og lokal Ollama. Nøkler hentes først fra miljøvariabler, eller fra operativsystemets nøkkelring via **Set API key...** i panelet. Alle lokale forhåndsinnstillinger i panelet bruker Ollama, og panelet har ikke noe felt for endepunkt. Se [Bruk AI med CamCraft](@/guide/automate/ai.md) for oppsett av leverandør, eksterne klienter, gjeldende begrensninger og fire gjennomgåtte CAM-oppgaver.

## Angre og gjør om

Hvert verktøy som gjør endringer, utgjør ett angresteg, og `undo` / `redo` går gjennom den samme historikken som Ctrl+Z / Ctrl+Y. I tilkoblet modus er det historikken til det åpne vinduet, så du kan angre et steg fra en agent for hånd, og agenten kan angre dine.

## Avvisninger

Et verktøy som ikke kan gjøre det det ble bedt om, svarer med en feil som navngir verktøyet og årsaken, for eksempel `edit_operation: ...`, og dokumentet forblir uendret. Et argument som verktøyet ikke kjenner, avvises i stedet for å bli ignorert, så en skrivefeil blir aldri tolket som "done". De samme årsakene som vinduet oppgir, gjelder: se [Lese en avvisning](@/guide/reference/refusals.md). En uventet intern feil fanges opp og rapporteres som en avvisning; den avslutter ikke økten.

`save_project` over filen som sist ble åpnet eller lagret, avvises når den filen på disken er endret etter at økten åpnet eller lagret den. Det kan for eksempel være et annet CamCraft-vindu, en `git pull` eller en kollega i en delt mappe som har skrevet til den. Feilmeldingen navngir filen. Lagre til en annen filbane, eller kall verktøyet på nytt med `overwrite: true` for å erstatte filen. I vinduet viser Save en forespørsel i det samme tilfellet.

Noen redigeringer lykkes med et `warning`-felt på toppnivå i stedet for en avvisning. For en **2D Pocket**-lomme inneholder `add_operation`, `edit_operation`, `set_tool` og `set_operation_area` `"warning"` når verktøyet ikke har noen posisjon inne i det nøyaktige området som `generate` vil ta snitt i (etter at verktøyradiusen og `stock_to_leave` er trukket fra), og varsler om at `generate` vil avvise det som smalere enn verktøyet. En **Slot**-`edit_operation` som endrer `width`, `stock_to_leave` eller `floor_radius` slik at verktøyet er bredere enn `width - 2 * stock_to_leave`, blir derimot avvist direkte og lar dokumentet være uendret.

## Sikkerhet

En agent må følge de samme reglene som deg. `verify` rapporterer hva som ville blokkere postprosesseringen, og `post` avviser med begrunnelse når en operasjon er utdatert, en operasjons egne kontroller har funnet noe utrygt, simuleringen finner et overskjær, eller en maskingrense er overskredet. En agent har ingen måte å hoppe over disse kontrollene på. Et postprosessert program må fortsatt prøves på vanlig måte: se gjennom det i G-kodeviseren, og prøvekjør det på maskinen (snitt i luft, enkeltblokk, redusert mating med override) før du skjærer i materiale. Se [Postprosessering](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Første kontroll

Kontroller først klientens status for CamCraft-serveren og listen over verktøy. Å liste opp verktøyene (`tools/list`) krever ingen forespørsel til en modell og ingen betalte kall til en leverandør. Hvis du bruker en ledetekst til en agent, kan leverandøren av agenten fakturere den samtalen:

> Bruk bare CamCraft-serveren. List opp verktøyene i den, og kall deretter `list_operation_types` med `{}`. Rapporter de tilgjengelige operasjonstypene. Ikke importer, rediger, generer, lagre eller postprosesser noe.

Vellykket betyr en liste over verktøy som ikke er tom, og et resultat med operasjonstyper, parametere og standardverdier, ikke bare at modellen sier at den er tilkoblet. I tilkoblet modus kaller du også `get_job` og sammenligner oppspenningen derfra med det åpne vinduet. Dette er skrivebeskyttet. I hodeløs modus er det normalt med en tom, uavhengig jobb. Ingen av kontrollene beviser at et maskineringsprogram er trygt. Hvis kontrollen mislykkes, les [Feilsøking av tilkoblingen](#connection-diagnostics) før du ber om noen redigering.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
