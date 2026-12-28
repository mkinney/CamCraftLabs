+++
title = "Agenți AI (MCP)"
description = "Permiteți unui agent AI să controleze CamCraft: configurare, moduri de rulare, instrumente, anulare și siguranță."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

CamCraft include un server [Model Context Protocol](https://modelcontextprotocol.io) (MCP). Un agent AI conectat la el poate construi o lucrare la fel cum ați face-o în fereastră: importă un model, definește semifabricatul, adaugă scule și operații, generează trasee de sculă, le verifică, post-procesează programul NC și anulează ce a făcut. Fiecare modificare făcută de un agent rulează aceeași comandă anulabilă pe care o folosește fereastra, astfel încât verificările și istoricul de anulare se comportă identic.

## Pornirea serverului

Serverul face parte din instrumentul în linie de comandă:

```
camcraft-cli mcp
```

Acesta comunică prin JSON-RPC 2.0 peste intrarea și ieșirea standard, câte un mesaj pe linie (transportul MCP stdio), astfel încât nimic altceva nu este afișat vreodată pe stdout. În mod normal nu îl rulați manual: un client MCP îl pornește ca proces copil și comunică cu el.

### Moduri de rulare

| Mod | Pornire | Ce controlează agentul |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Un singur document păstrat în memorie de server. Fără fereastră. |
| **Atașat la aplicația deschisă** | Porniți aplicația cu `camcraft-ui --mcp-port <port>` (sau setați `CAMCRAFT_MCP_PORT`), apoi clientul rulează `camcraft-cli mcp --connect 127.0.0.1:<port>` | Documentul din fereastra deschisă, în timp real: urmăriți agentul cum lucrează, iar pașii săi ajung în istoricul de anulare al ferestrei. |

Modul atașat este dezactivat dacă nu îl cereți. Aplicația ascultă numai pe adresa de loopback (127.0.0.1), deservește câte un client pe rând și deconectează în mod implicit un client care nu trimite nicio linie completă timp de 300 de secunde. O sesiune `--mcp-port` activă cedează, de asemenea, locul după 30 de minute (sau după `--mcp-idle-timeout` când acesta este mai lung), dacă un alt client așteaptă să se conecteze. Un client din coada de așteptare care a trimis un mesaj înaintea unei închideri curate este considerat în continuare în așteptare, deoarece TCP nu poate deosebi o închidere curată de o închidere doar a sensului de scriere (write-side half-close) care așteaptă un răspuns. Portul `0` alege un port liber.

Setați `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` pentru un interval de inactivitate mai lung. `CAMCRAFT_MCP_IDLE_TIMEOUT` furnizează aceeași valoare; opțiunea are prioritate. Utilizați un număr întreg nenegativ de secunde care încape într-un întreg fără semn pe 64 de biți. `0` dezactivează expirarea la inactivitate, inclusiv după autentificarea pe legătura UI, și dezactivează cedarea sesiunii după 30 de minute. O variabilă de mediu goală folosește valoarea implicită. O valoare nevalidă oprește pornirea cu o eroare care o numește. Legătura UI necesită în continuare un mesaj hello valid în cel mult cinci secunde. Limitele de linie, regula unui singur client și oprirea rămân neschimbate. Setați această opțiune în aplicație, nu în puntea stdio. Puntea nu se reconectează automat când aplicația închide o conexiune.

<a id="setting-up-an-mcp-client"></a>

### Configurarea unui client MCP

Utilizați în client un server **stdio local**. Clientul pornește `camcraft-cli`; nu introduceți adresa TCP a aplicației ca URL HTTP sau SSE. Modul atașat folosește tot CLI ca punte stdio.

Aceste instrucțiuni au fost verificate față de sursa CamCraft de după v0.26.0 și față de documentația clienților la care se face trimitere. Meniurile clienților se pot schimba.

#### Găsirea executabilului instalat

Utilizați calea completă, nu o comandă simplă care depinde de PATH-ul clientului. Păstrați instalarea completă, inclusiv resursele ei.

| Sistem de operare și instalare | Calea CLI | Calea aplicației pentru modul atașat |
|---|---|---|
| macOS, aplicația mutată în `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Program de instalare Windows, folderul implicit per utilizator | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Arhivă zip portabilă Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB sau RPM | `/usr/lib/camcraft/camcraft-cli` (încapsulat și de `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (încapsulat și de `/usr/bin/camcraft`) |
| Arhivă tarball Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

Pe macOS, o altă locație a aplicației schimbă prefixul. Programul de instalare Windows efectuează în mod implicit o instalare per utilizator. Modul său **all users** propune în schimb `%ProgramFiles%\camcraft`. Oricare dintre foldere poate fi schimbat. Utilizați folderul real din ținta comenzii rapide. Expandați `%LOCALAPPDATA%` sau `%ProgramFiles%` în calea completă înainte de a o pune într-o intrare de client; aceste prescurtări din tabel nu sunt variabile de client portabile. O arhivă portabilă poate fi extrasă oriunde. Pentru AppImage, Flatpak sau Snap, utilizați mecanismul de lansare al pachetului respectiv; nu presupuneți că executabilul său intern are calea din arhiva tarball.

Folderele Windows și Linux au nevoie de `assets/posts` și `assets/machines` lângă executabil. Pachetul macOS le păstrează în `Contents/Resources/assets`. Legăturile simbolice către executabilul instalat sunt acceptate începând cu v0.25.0. O **copie** a fișierului binar singur, fără restul instalării, nu este o instalare: acesta nu poate găsi acele resurse. Nu îl mutați din folderul său.

Exemplele de mai jos folosesc calea macOS. Înlocuiți-o cu calea instalării dumneavoastră înainte de utilizare. În JSON, aplicați secvențe escape barelor oblice inverse din Windows, de exemplu `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. În TOML, un șir literal precum `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` nu necesită dublarea barelor oblice inverse. Nu puneți ghilimele de shell în interiorul unei valori de comandă JSON sau TOML.

#### Alegerea modului headless sau atașat

| Client | Configurație headless | Configurație atașată |
|---|---|---|
| Claude Code | `claude mcp add` cu argumentul final `mcp`, prezentată mai jos | Aceeași comandă cu `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | Aceeași intrare cu `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | Același tabel cu `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | Aceeași intrare cu `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Pentru modul **atașat**, porniți mai întâi aplicația instalată. Într-un Terminal macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Pe Linux, puneți între ghilimele, în același mod, calea completă a aplicației instalate. În Windows PowerShell, folosiți operatorul de apel și calea dumneavoastră reală, de exemplu:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Păstrați această aplicație deschisă. Folosiți același port în configurația clientului. Deconectați ceilalți clienți atașați: aplicația deservește doar unul odată. Pentru portul `0`, citiți portul selectat din jurnalul aplicației și înlocuiți `7777` de mai jos. Modul headless nu are nevoie de aplicație și nu partajează documentul sau istoricul de anulare al ferestrei deschise. Fiecare proces headless își deține documentul în memorie. Salvați proiectul în mod explicit dacă trebuie să păstrați modificările ulterioare după închiderea procesului.

#### Claude Code

Rulați **una** dintre aceste comenzi în shell. Opțiunile dinaintea `--` aparțin de Claude Code; comanda și argumentele de după el aparțin de CamCraft. Domeniul utilizator stochează intrarea în `~/.claude.json`, pentru toate proiectele.

Headless:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Atașat:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Pe Windows, folosiți aceeași comandă cu o cale către executabilul Windows pusă între ghilimele. Nu puneți `&` înaintea acelei căi: Claude Code, nu PowerShell, îl lansează. Pentru a schimba modul, eliminați intrarea veche cu `claude mcp remove --scope user camcraft`, apoi adăugați cealaltă formă. Porniți o sesiune Claude Code nouă. Folosiți `claude mcp get camcraft` sau `/mcp` pentru a verifica starea conexiunii și permisiunile instrumentelor. Consultați [referința MCP pentru Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Deschideți **Settings > Developer > Edit Config**. Integrați intrarea `camcraft` în obiectul `mcpServers` existent; păstrați celelalte servere.

| SO | Fișier de configurare |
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

Atașat, după pornirea ascultătorului din aplicație:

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

Salvați, închideți complet Claude Desktop, apoi redeschideți-l. Verificați în **Connectors** instrumentele CamCraft. CamCraft în sine nu are nevoie de un wrapper Node.js sau `npx`. Consultați [ghidul oficial de configurare a serverelor locale](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Integrați **un singur** tabel în `~/.codex/config.toml` (sau în configurația din directorul `CODEX_HOME` personalizat). Nu declarați același tabel de două ori. Fișierul `.codex/config.toml` al unui proiect de încredere poate conține, de asemenea, această intrare.

Headless:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Atașat:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Porniți o sesiune Codex nouă. `codex mcp list` afișează serverele înregistrate; folosiți `/mcp` în clientul din terminal pentru a examina instrumentele disponibile. Consultați [referința MCP pentru Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Folosiți `.cursor/mcp.json` în proiect sau `~/.cursor/mcp.json` pentru toate proiectele de pe acest computer. Integrați serverul în obiectul existent. Acestea sunt setări locale ale editorului/CLI, nu o configurare pentru un Cloud Agent găzduit.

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

Atașat:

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

Salvați fișierul. Verificați serverul în setările MCP din Cursor, activați-l și reconectați-l dacă este necesar. Păstrați aprobarea instrumentelor activată în timpul primei verificări. Consultați [referința MCP pentru Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Diagnosticarea conexiunii

| Simptom | Verificare și acțiune |
|---|---|
| Executabilul nu este găsit, `ENOENT` sau procesul nu pornește | Verificați calea completă din mediul clientului. Păstrați spațiile în interiorul unui singur șir de comandă. Folosiți `camcraft-cli.exe` pe Windows. Variabila PATH a unui terminal poate diferi de PATH a unui client desktop. |
| `no posts folder found` sau `no machines folder found` | Restaurați pachetul complet. Folosiți executabilul instalat din el sau o legătură simbolică, nu un binar copiat. Afișarea cu succes a listei de instrumente nu dovedește, singură, că fișierele post-procesoarelor sunt prezente. |
| `camcraft-cli: mcp --connect ...` raportează conexiune refuzată | Porniți mai întâi aplicația cu `--mcp-port 7777`. Folosiți același port. Nu configurați HTTP/SSE. |
| Clientul atașat așteaptă sau se deconectează | Deconectați celălalt client. Reconectați după expirarea timpului de inactivitate de cinci minute. Verificați jurnalul aplicației și jurnalul MCP al clientului. |
| Niciun instrument după o modificare a configurației | Verificați sintaxa JSON/TOML, reporniți sau reconectați clientul și verificați starea și permisiunile serverului în client. |
| Un instrument refuză o cale de fișier | Citiți motivul indicat în mesaj. Folosiți o cale absolută pe computerul pe care rulează serverul. Verificați accesul și restricțiile instrumentului. În modul live, `open_project` și `new_document` refuză să înlocuiască documentul deschis; folosiți File > Open sau File > New în aplicație. Nu relaxați un refuz doar pentru ca un test să treacă. |

## Ce poate face un agent

Fluxul obișnuit este `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Răspunsul serverului la primul mesaj al clientului spune același lucru, iar `get_job` returnează oricând întregul document. Lista actuală și autoritativă de instrumente este cea returnată de apelul `tools/list` al clientului; grupurile de mai jos sunt instrumentele din ramura `main` actuală.

| Domeniu | Instrumente |
|---|---|
| Document și istoric | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Ajutor | `list_tips` |
| Modele, grupuri de modele și geometrii partajate | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| Profiluri DXF și SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Text de gravat | `insert_text` |
| Operații rapide (forme definite prin cote) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Text cu font de contur (forme închise) | `insert_outline_text` |
| Amplasări și work offset-uri | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Dispozitive de prindere și prinderea piesei | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Scule și portscule | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materiale și date de așchiere | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Fișa amplasării | `export_setup_sheet_pdf` |
| Lucrare de simulare | `export_sim_job` |
| Corpuri și numere de scule | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Elemente componente și ansambluri de scule | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operații | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Foldere de modele de repetiție | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Matrice de găuri pornind de la numere (fără model) | `add_hole_pattern` |
| Imbricare pe tablă (aranjare fără stare) | `nest_sheet` |
| Adăugarea sau scoaterea unei singure găuri selectate dintr-o listă de găuri | `add_picked_hole`, `remove_picked_hole` |
| Planul înclinat (3+2) al unei operații plane, pornind de la o singură față plană selectată | `set_tilt_from_face` |
| Selectarea geometriei | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generare, verificare, post-procesare | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Inspecție nominală Agie | `create_agie_inspection`, `export_agie_inspection` |
| Import de măsurători cu palpatorul | `import_probe_results` |

Instrumentele pentru filele de documente funcționează numai într-o fereastră live atașată. `list_documents` returnează identificatori stabili și indică fila activă. `activate_document` și `close_document` refuză cât timp o post-procesare rulează sau se oprește. Celelalte instrumente MCP acționează asupra filei active; schimbările de filă din interfața grafică nu sunt comunicate agentului. Lucrul suspendat așteaptă până când fila sa redevine activă.

O geometrie partajată este o listă de selecții cu nume, pe care operațiile o vor putea partaja; operațiile nu pot avea încă o legătură cu una. `create_shared_geometry` primește `picks` (identificatori `list_features` de pe modele de piesă sau profiluri DXF; repetările exacte sunt eliminate) și o etichetă opțională și dă geometriei o cheie stabilă `GeometryN`. Instrumentele de redenumire și ștergere primesc cheia sau eticheta. Redenumirea păstrează cheia și selecțiile; ștergerea nu modifică niciun model, iar anularea îi readuce selecțiile. Fiecare modificare este un singur pas de anulare, iar o selecție greșită, o etichetă goală sau deja folosită ori un nume necunoscut este refuzat cu un mesaj care îl numește, fără nicio modificare. `list_shared_geometries` este numai pentru citire. Geometriile partajate sunt salvate în fișierul proiectului; un proiect care conține una nu poate fi deschis de o versiune mai veche.

`list_tips` returnează sfaturile din Ajutor ca date. Este numai pentru citire și nu modifică nici documentul, nici istoricul de anulare. Aceleași patru sfaturi se găsesc în **Help > Tips** din fereastră, iar pagina de start poate afișa un sfat sub acțiunile obișnuite. Sfatul de pe pagina de start este ascuns cât timp rulează o generare, un import, o sarcină AI sau o precalculare a semifabricatului. **Don't show again** se păstrează în preferințele fiecărui utilizator, iar **Help > Tips** rămâne disponibil și poate restabili sfatul de pe pagina de start. **Show me** deschide pagina din ghid a unui sfat.

`finish_setup_guide` creează o amplasare nouă într-un singur apel. Parametrul opțional `builtin` sau `path` dă amplasării propria mașină, iar parametrul opțional `post` (numele unui post-procesor integrat din `list_posts`) îi dă propriul post-procesor; dacă `post` este omis, se folosește post-procesorul documentului. Un apel care setează un post-procesor cere mai întâi confirmare, ca orice modificare a post-procesorului.

`list_operation_types` returnează parametrii fiecărui tip de operație, tipurile și valorile lor implicite; `list_tool_catalog` și `list_holder_library` returnează sculele și portsculele integrate pe care un agent le poate adăuga. `list_tool_catalog` primește un filtru: `kind` (de exemplu `"drill"`), un interval `min_diameter` / `max_diameter` în mm, `query` (text din nume) și `compact: true` pentru rânduri scurte. Întregul catalog este prea lung pentru limita de răspuns a panoului de chat AI.

`import_model` răspunde cu `source`, `path` și `sha256` ale fișierului cu care modelul are o legătură, atât la primul import, cât și la o actualizare. Acceptă fișiere SolidCraft `.sc` și `.solidcraft`. O actualizare returnează și `changes`, marchează operațiile modelului ca depășite și nu generează și nu rulează post-procesorul. `set_model_link` face parte din setul de instrumente de bază pe care panoul AI Chat îl trimite unui model local.

`turn_part` rotește piesele unei amplasări la fel ca rândurile de rotire din pagina Setups. `deg` reprezintă trei unghiuri în jurul axelor X, Y și Z: piesele se rotesc **până la** aceste unghiuri, față de poziția în care au fost modelate, sau, cu `by: true`, **cu** aceste unghiuri, față de poziția lor actuală. `pivot` păstrează punctul piesei pe originea WCS (`wcs_origin`, valoarea implicită) sau păstrează pe loc centrul volumului de încadrare al pieselor (`part_centre`). `setup` numește amplasarea; fără el se folosește amplasarea activă. Un apel este un singur pas de anulare. El este refuzat, cu un mesaj care numește problema, pentru o amplasare necunoscută, un `deg` care nu conține trei numere, un alt pivot, o amplasare fără nicio piesă și o rotire care nu schimbă nimic.

`add_operation` și `edit_operation` primesc `rest.source` cu oricare dintre cuvintele pe care le listează `list_operation_types`, `entered_tool` sau `previous_operations`. O cheie pe care grupul rest nu o are, de exemplu `rest.previous_tool`, este în continuare refuzată cu un mesaj care o numește.

Pentru o operație `Drill`, `top_z` este planul R al ciclurilor de găurire (unde se oprește deplasarea rapidă și începe mișcarea de avans, nu gura găurii). O operație `Drill` nouă are implicit `top_z` la 2 mm deasupra părții de sus a modelului (sau la 2 mm deasupra părții de sus a semifabricatului pentru `add_hole_pattern`). Dacă setați `top_z` pe partea de sus a unei găuri, operația se generează și trece în continuare prin post-procesor, cu o notă `R plane on hole top:`.

Pentru o operație `Contour`, `add_operation` și `edit_operation` primesc opțional `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, valori implicite `0.25`, `1`, `0`) și `finish_feed` (mm/min, valoare pozitivă). Transmiterea `"finish": {}` activează secvența cu valorile implicite, `"finish": null` o elimină, `"finish_feed": null` șterge avansul specific, astfel încât trecerile de finisare și cele de netezire în gol preiau `feed`, iar omiterea oricăreia dintre chei păstrează valoarea ei actuală.

`add_accessory` primește `preset` pentru o falcă moale, una dintre cele nouă dimensiuni standard (vedeți [Prinderea piesei](@/guide/set-up/workholding.md)). `add_accessory` și `set_accessory` primesc `bolt_centres`, `screw` și `material` pentru o falcă moale; `null` șterge centrele șuruburilor sau șurubul. O presetare necunoscută, un `preset` pe alt tip de accesoriu și un material necunoscut sunt refuzate cu un mesaj care le numește.

### Referința instrumentelor și promptul pentru modelul local

`camcraft-cli mcp reference` afișează un tabel Markdown cu toate instrumentele, cu argumentele și descrierea completă ale fiecăruia. Citește același tabel ca `tools/list`, așa că nu este niciodată depășit. `camcraft-cli mcp prompt` afișează un prompt compact pentru un model local (de exemplu prin Ollama, LM Studio sau `llama-server`): regulile de lucru, apoi câte un rând pentru fiecare instrument. Presetarea Local Prompt-JSON din panoul AI Chat trimite aceleași reguli.

### Aliniere și origini

`align_part_cylinder` primește o selecție `pick` a unui perete cilindric din `list_features`. Alegeți `target: "x"`, `"y"` sau `"z"` (implicit Z). Opțiunea `flip` inversează axa; `angle_deg` rotește piesa aliniată în jurul acesteia. Aceasta modifică alinierea piesei, nu WCS.

`place_setup_origin` păstrează rotația WCS. Setați `source` la `model_box` sau `stock_box`, cu `point: "corner"` sau `"centre"`. Folosiți `source: "vertex"` cu o selecție `pick` de vârf pentru a o așeza pe un element al modelului. Ambele instrumente acceptă o amplasare indicată prin nume cu `setup`; dacă lipsește, se folosește amplasarea activă. Fiecare modificare este un singur pas de anulare.

### Opțiuni de post-procesor

`get_post_options {}` citește opțiunile documentului. Dați `setup` pentru a citi opțiunile rezultate ale unei amplasări indicate prin nume și starea `follows_document`. `set_post_options` folosește aceeași țintă explicită: fără `setup` se modifică documentul, chiar și când este activă altă amplasare. Câmpurile omise își păstrează valorile curente.

De exemplu, `set_post_options {"setup":"Finish","per_op":true}` îi dă amplasării Finish opțiuni proprii. `set_post_options {"setup":"Finish","follow":true}` o face să urmeze din nou documentul. Nu combinați `follow: true` cu câmpuri de opțiuni. Opțiunile includ `skip_stops`, `per_op`, `threading` (`g32` sau `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` și `explain`. Citiți `tools/list` pentru valorile acceptate.

`detect_holes` raportează în câmpul `skipped` găurile pe care nu le creează: citiți-l înainte de a presupune că fiecare gaură a devenit o operație. O alezare refuzată nu este înlocuită pe tăcute cu o găurire cu burghiul. Cu `model`, fiecare gaură are un `floor`: `through`, `confirmed` sau `unresolved` (o ieșire în aer, nu un fund).

### Simulare NC externă

`simulate_gcode` este disponibil prin MCP headless, peste stdio local. Furnizați un fișier local obișnuit, UTF-8, de încredere, aflat în directorul de lucru al serverului. Verificarea căii este o convenție pentru date de intrare de încredere. O intrare din director se poate schimba între verificare și deschidere. Fișierele sunt limitate la 16 MiB și la un buget al analizorului de 100,000 (o sută de mii) de mișcări. Ciclurile fixe se numără după expandarea lor estimată, înainte de a rula. Transmiteți `path` și valoarea reală `initial_position_mm` ca `[X, Y, Z]` în sistemul de coordonate de lucru al primei mișcări. Folosiți `tool_map` pentru a lega un număr de sculă din program de o sculă din document, de exemplu `{"7":"EM-0400-2FL"}`. Celelalte numere T folosesc numerele sculelor din document. Furnizați `setup` pentru a selecta o amplasare indicată prin nume sau omiteți-l pentru a folosi amplasarea activă. Valoarea implicită pentru `dialect` este `rs274`. Consultați `tools/list` pentru dialectele ISO G-code de frezare acceptate. PICOMAX Klartext nu intră în domeniul acestui instrument.

Răspunsul include numărul de secțiuni și de mișcări, semifabricatul eșantionat și abaterea, când amplasarea are o țintă. Constatările includ numerele liniilor sursă, când sunt disponibile. Problemele și notele la nivel de program descriu verificările care nu au o linie sursă sau care nu au putut fi efectuate. Dispozitivele de prindere sunt evaluate după caroiajele lor închise, ca în `verify`, așa că o sculă poate trece prin golul dintr-o menghină. Un dispozitiv de prindere fără un caroiaj închis este evaluat după caseta sa de încadrare. Raportul lasă neatinse documentul și operațiile sale generate.

### Scripturi de post-procesor

`list_posts {}` listează post-procesoarele încorporate și fișierele `.cps` ale utilizatorului. Fiecare rând indică tipurile de mașini acceptate, unitățile programului, extensia fișierului și opțiunile declarate. `select_post {"post":"Haas"}` selectează post-procesorul documentului într-un singur pas de anulare. Dați o cale `.cps` pentru un script personalizat sau `null` pentru cel implicit.

`preview_post` rulează un script și returnează textul programului fără a scrie un fișier. Dați `source` sau `path` și un `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Omiteți `sample` pentru a folosi operațiile documentului și mașinile montate pentru ele. Dați `machine` numai pentru un exemplu. O eroare de script returnează `ok: false` și linia erorii, numărată de la unu. `findings` dă avertismentele în forma constatărilor lui `verify`.

Când poarta de verificare a programului sau un avertisment refuză `post` sau `preview_post`, răspunsul își păstrează textul și adaugă conținut structurat: `reason` (același text) și `findings`, în forma constatărilor lui `verify`. Un `post` scris își enumeră propriile avertismente în `findings`.

`save_post_script {"file":"my-post","source":"..."}` salvează în `CAMCRAFT_POSTS` sau în `camcraft/posts` din dosarul de date al utilizatorului. Dați un nume de fișier simplu. Folosiți `"overwrite": true` pentru a înlocui un fișier existent. Aplicația în execuție cere confirmare înainte de a salva sau de a selecta un post-procesor. Porniți serverul headless (`camcraft-cli mcp`) cu `--allow-post-save` pentru a permite salvarea.

`get_readback {}` rulează post-procesorul montat al documentului fără a scrie un fișier. Poate verifica un singur program de la post-procesorul încorporat Heidenhain Klartext într-un sistem de coordonate acceptat. Raportul consultativ dă `verdict`, `blocks_post`, `findings` și numărul constatărilor omise (`more`). Fiecare constatare dă o regulă, o severitate, linia din program sau `null` și un mesaj. Pentru o ieșire neacceptată, verdictul este `not-checked`, iar raportul dă motivul. Dacă post-procesorul refuză programul, instrumentul returnează acel refuz. Răspunsul `post` include un raport `readback` pentru programul pe care l-a scris, inclusiv când se folosește o suprascriere a post-procesorului.

<a id="agie-nominal-inspection"></a>

### Inspecție nominală Agie

Montați șablonul Classic 2S pe amplasarea activă. Așezați un DXF pe partea de sus a unei casete de referință de 10 mm și setați originea Z de lucru la partea ei superioară. Folosiți `list_features` pentru a identifica chain-ul închis. Transmiteți către `create_agie_inspection` ID-ul său, numele desenului tehnic, numele operației, scula de tip sârmă de 0.25 mm și centrul găurii de 3 mm. Coordonatele de pornire sunt XY globale, în milimetri. Operația nu are regim de prelucrare prin electroeroziune și poate fi salvată și redeschisă.

Apelați `export_agie_inspection` cu numele operației salvate și un director nou. Ultima parte a numelui directorului dă numele de bază, cu majuscule, al fișierului DOS. Echivalentul în CLI este `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Formularul de creare din aplicația desktop se află la **Setup → Post → Agie nominal inspection**. Selectați operația salvată pentru a folosi **Export Agie inspection setup**.

Importați geometria ISO și păstrați fișierul SBR al acesteia lângă SBL în timpul importului de script. Creați o piesă nouă și confirmați că are zero pași de lucru. Piesa nativă are lungimea și lățimea zero, deoarece dimensiunile XY ale semifabricatului fizic sunt necunoscute. Conturul folosește punctul de referință de lucru al proiectului. Z-ul fizic al semifabricatului și cursa fără limite declarate ale mașinii rămân neverificate. Lucrarea selectează lead-ul perpendicular implicit al controlului. Fixarea, traseele reale de intrare și de ieșire și setările efective de eroziune rămân neverificate.

Pe Classic 2S offline, verificarea formală a lucrării raportează o tehnologie nedefinită (`Technologie: te definiëren`). Verificarea întregii piese raportează și că cotele ei sunt prea mici (`Dimensions X, Y, Z: Waarde te laag`), deoarece piesa de inspecție înregistrează zero pentru lungimea și lățimea ei necunoscute.

### Lucrare de simulare

`export_sim_job` scrie lucrarea de simulare a unei singure amplasări într-un `directory` nou sau gol; `setup` este necesar când proiectul are mai multe amplasări. Este același export ca [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), unde sunt enumerate fișierele și refuzurile. Nu modifică niciun document.

### Biblioteci de scule și tabele de scule ale mașinii

`import_tool_library` și `export_tool_library` acceptă fișiere native `.camtools`, precum și tabele de scule `.csv` Tormach PathPilot și biblioteci `.TCM` Hurco WinMax. Transmiteți opțional `format` (`"auto"`, `"camtools"`, `"pathpilot"` sau `"hurco"`) și `units` (`"mm"` sau `"inch"`, implicit unitățile documentului pentru tabelele controlului). Un export Hurco `.TCM` refuză o sculă a cărei portsculă nu declară lungimea de referință (un profil desenat, un corp importat, un ansamblu suprapus de elemente componente): exportați o astfel de sculă în `.camtools`. Consultați [Scule și biblioteci de scule](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) pentru corespondența câmpurilor și refuzuri.

### Elemente componente și ansambluri de scule

O sculă cu plăcuțe amovibile poate fi construită din elemente componente: o portsculă sau un adaptor, un corp de freză cu locașuri pentru plăcuțe și o plăcuță amovibilă. `list_tool_components` listează elementele componente încorporate, biblioteca dumneavoastră de elemente componente și elementele componente din document. Cu `compatible_with` păstrează numai elementele componente care se potrivesc cu unul dat, de exemplu corpurile de freză care primesc o anumită plăcuță. `set_tool_assembly` suprapune elemente componente din document pe o sculă, iar diametrul sculei, raza la colț și corpul portsculei rezultă din această stivă. `get_tool_assembly` citește înapoi stiva. `upsert_tool_component` editează un element component partajat, iar fiecare sculă construită din el se modifică în același pas de anulare. `set_tool_component_mesh` îi dă unui element component corpul dintr-un fișier STEP, STL sau OBJ, poziționat după sistemul său de coordonate de montare, la fel ca în cazul corpului unui arbore principal sau al unui strung. `edit_user_holder` editează o portsculă după forma ei (con, sistem de strângere, alezaj, lungime de referință, partea frontală și diametrul maxim), ca în formularul portsculei, într-un singur pas de anulare. `sync_tool_component` preia în document copia din bibliotecă a unui element component. `save_library_component` și `delete_library_component` modifică fișierul bibliotecii dumneavoastră de elemente componente. Acestea sunt modificări de fișier și nu pot fi anulate. Elementele componente încorporate pot fi doar citite.

### Generarea în fundal și anularea

În modul **Headless** (`camcraft-cli mcp`), `generate` rulează pe un fir de execuție de lucru în fundal (câte o operație pe rând, în ordinea din program, pentru `generate {}` fără nume, omițând operațiile care sunt deja actuale sau care au fost eliminate înainte să le vină rândul). Modul atașat (`--connect`) rămâne sincron.

O operație refuzată nu oprește un `generate` fără nume: fiecare operație următoare este totuși generată, iar fiecare generare este un pas real, care poate fi anulat, ca în aplicație. Apelul răspunde apoi cu o eroare care numește fiecare operație refuzată, câte una pe rând, în ordinea din program, și cu un ultim rând `generated: A, B` cu operațiile pe care le-a generat. Un `generate` cu nume regenerează operațiile pe care le numește, indiferent de starea lor. `cam.generate()` dintr-un script funcționează la fel. Pentru a reconstrui toate operațiile, actuale sau nu, consultați [Regenerarea tuturor operațiilor](@/guide/automate/mcp-regenerate-all.md).

Cât timp rulează un proces de lucru `generate` headless:

- Celelalte apeluri răspund imediat pe firul de execuție al sesiunii, așa că răspunsurile JSON-RPC pot sosi în altă ordine decât cererile (se asociază după `id`).
- `get_job` citește imediat documentul activ și raportează starea curentă a operației (`"never"` sau `"stale"`) până când procesul de lucru termină și depune traseul (`"ok"`).
- `save_project` răspunde imediat și scrie documentul așa cum este în acel moment, fără traseul care nu a fost încă depus (se aplică în continuare regulile obișnuite pentru fișiere numai în citire și pentru `overwrite` în cazul fișierelor învechite).
- Un al doilea `generate` este refuzat cât timp un worker este activ, inclusiv cât timp un worker anulat încă se oprește (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` și `new_document` sunt refuzate cât timp rulează un worker (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Editarea sau anularea modificărilor operației țintă cât timp rulează worker-ul ei este permisă, dar când worker-ul termină, CamCraft verifică dacă operația și traseul din cache mai corespund cu ceea ce a fost pregătit; dacă s-au schimbat, rezultatul este abandonat, iar `generate` răspunde cu o eroare (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Ștergerea operației țintă cât timp rulează worker-ul ei (`delete_operation`, un `undo` al adăugării ei sau o redenumire) oprește generarea. Apelul care a eliminat-o răspunde primul. Apoi `generate` răspunde imediat cu o eroare (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), cu o linie `not generated: A, B` pentru operațiile din coadă pe care le lasă negenerate. Worker-ul este anulat ca mai jos și își eliberează locul când ajunge la următorul său punct de anulare.
- Trimiterea notificării JSON-RPC `notifications/cancelled` cu `{ "requestId": <id> }` anulează un `generate` headless corespunzător: operațiile rămase în coadă sunt eliminate, nu se trimite niciun răspuns pentru notificare sau pentru id-ul cererii anulate, iar orice rezultat aflat în lucru este abandonat fără a modifica documentul sau istoricul de anulare. Generatoarele care acceptă anularea verifică în mod cooperativ dacă s-a cerut anularea, ca să se oprească devreme și să elibereze locul worker-ului: scara 3D Pocket și inelele waterline la fiecare nivel Z, familia raster (Parallel, Scallop, Blend și Swarf) la următoarea linie, loft-ul Morph la următorul nivel, trecerile Pencil și Corner la următoarea muchie sau secvență, verificarea cozii și a portsculei din verificator la fiecare înălțime de așchiere, precum și la granițele de pornire și post-rest ale unei sarcini de generare. Un generator anulat nu returnează niciun traseu. Celelalte treceri își termină pasul curent înainte de a elibera locul, așa că un al doilea `generate` poate fi refuzat o vreme. La EOF pe intrarea standard, serverul așteaptă ca un worker activ neanulat să termine și să își scrie răspunsul înainte de a se închide.

### Imbricare pe tablă

`nest_sheet` așază piese 2D pe table dreptunghiulare și răspunde cu aranjamentul sub forma unei propuneri fără stare: poziționările pe fiecare tablă, numărătorile și gradul de utilizare, precum și piesele neamplasate, cu motivul dat de solver. Fiecare poziționare precizează `tx`, `ty`, `angle_deg` și `mirrored`. Aplicați-le în această ordine: oglindiți pe X (`x` în `-x`) când `mirrored` este setat, apoi rotiți în sens antiorar în jurul originii coordonatelor piesei cu `angle_deg`, apoi deplasați cu `tx` și `ty`. Pentru o piesă oglindită la 90 sau 270 de grade, o ordine diferită dă o poziție diferită.

## Exemplu de sesiune

Fiecare apel este un `tools/call`; răspunsurile de mai jos sunt prescurtate.

1. `import_model { "path": "bracket.step" }` - modelul este adăugat în document.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - semifabricatul pentru amplasarea activă. O cutie sau un cilindru păstrează locul semifabricatului de tip cutie sau cilindru al amplasării (de exemplu, după `fit_stock`); dați `origin` ([x, y, z], mm) pentru a-l poziționa. O amplasare care nu are încă semifabricat sau are un semifabricat dintr-un model pornește din origine. Un semifabricat dintr-un model stă pe modelul său și refuză `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - scula este adăugată în document.
4. `list_operation_types {}`, apoi `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - o operație inițializată cu valorile implicite ale tipului. Nu este încă generată.
5. `generate {}` - trasee pentru fiecare operație care nu este la zi.
6. `verify {}` - constatările pentru fiecare operație și verificarea de la post-procesare la nivel de program; `"ok"` este adevărat numai când programul post-procesat ar fi scris.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - numele fișierelor scrise sau motivele refuzului.
8. `undo {}` - anulează ultima modificare dacă rezultatul nu este cel dorit.

## Panoul AI Chat

Fereastra are un panou andocabil pentru a discuta cu un model AI fără a ieși din aplicație. Deschideți-l din **View > Panels > AI Chat**; se deschide lângă Properties. Apelează aceleași instrumente MCP ca un agent extern, așa că fiecare editare este o comandă care poate fi anulată, cu aceleași verificări.

Ce oferă panoul:

- **Provider** și **Model**. Furnizorii sunt Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON și Local Q&A (Read-Only). **Choose model** listează modelele furnizorului. Rândurile de sub el arată unde rulează furnizorul și ce poate face modelul.
- **Offline only** refuză orice presetare cloud înainte de a se trimite ceva.
- **Attach selection** trimite selecția curentă împreună cu promptul. Este dezactivată până când o bifați. **Attach screenshot** este dezactivat: panoul indică faptul că nu este disponibilă capturarea de imagini din viewport.
- O casetă **Prompt** cu **Send** și **Cancel**. Fiecare instrument apelat de model apare ca un card cu starea lui.
- Un model cu instrumente rulează direct majoritatea acestora, dar cere mai întâi confirmarea pentru un instrument care post-procesează, șterge ceva (fiecare instrument `delete_`), înlocuiește documentul, citește sau scrie un fișier (orice apel cu `path` sau `output`) ori schimbă mașina, post-procesorul, masa trunnion, lucrarea pe tablă, modul piesă în arborele principal sau clasificarea prinderii piesei. Exemple: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** și **load_machine**. Un model local fără instrumente și **Local Prompt-JSON** cer confirmarea înaintea fiecărui instrument care modifică documentul. **Local Q&A (Read-Only)** nu rulează niciun instrument și afișează un banner. O solicitare de confirmare afișează **Confirmation required**, instrumentul și argumentele lui, cu **Allow** și **Deny**. Deny îi comunică modelului că utilizatorul a refuzat.
- **Undo Turn** anulează toate modificările unei runde de chat cu un singur clic. Este dezactivat și refuză după ce ați făcut ulterior o modificare manuală.

Panoul aplicației desktop native se conectează la furnizorii cloud și la Ollama local. Cheile sunt preluate mai întâi din variabilele de mediu, iar dacă nu se găsesc acolo, din portcheiul sistemului de operare, prin **Set API key...** din panou. Toate presetările locale ale panoului folosesc Ollama, iar panoul nu are un câmp pentru endpoint. Consultați [Folosiți AI cu CamCraft](@/guide/automate/ai.md) pentru configurarea furnizorului, clienți externi, limitele actuale și patru sarcini CAM rezolvate.

## Anulare și refacere

Fiecare instrument care face modificări reprezintă un singur pas de anulare, iar `undo` / `redo` parcurg același istoric ca Ctrl+Z / Ctrl+Y. În modul atașat, acesta este istoricul ferestrei deschise, așa că puteți anula manual un pas al unui agent, iar agentul îl poate anula pe al dumneavoastră.

## Refuzuri

Un instrument care nu poate face ce i s-a cerut răspunde cu o eroare care numește instrumentul și motivul, de exemplu `edit_operation: ...`, iar documentul rămâne neschimbat. Un argument pe care instrumentul nu îl cunoaște este refuzat, nu ignorat, astfel încât o greșeală de tastare nu apare niciodată drept "done" (gata). Se aplică aceleași motive pe care le dă fereastra: consultați [Citirea unui refuz](@/guide/reference/refusals.md). O eroare internă neașteptată este interceptată și raportată ca refuz; ea nu încheie sesiunea.

`save_project` peste fișierul deschis sau salvat ultima dată este refuzat când acel fișier de pe disc s-a modificat după ce sesiunea l-a deschis sau l-a salvat. De exemplu, l-a scris o a doua fereastră CamCraft, un `git pull` sau un coleg într-un folder partajat. Eroarea numește fișierul. Salvați într-o altă cale sau apelați din nou instrumentul cu `overwrite: true` pentru a înlocui fișierul. În fereastră, Save afișează o solicitare de confirmare în același caz.

Unele editări reușesc cu un câmp `warning` la nivelul superior, în loc de un refuz. Pentru un **2D Pocket**, `add_operation`, `edit_operation`, `set_tool` și `set_operation_area` includ `"warning"` când scula nu are nicio poziție în interiorul regiunii exacte pe care o va așchia `generate` (după scăderea razei sculei și a `stock_to_leave`), avertizând că `generate` o va refuza ca fiind mai îngustă decât scula. În schimb, un `edit_operation` pentru **Slot** care modifică `width`, `stock_to_leave` sau `floor_radius` astfel încât scula să fie mai lată decât `width - 2 * stock_to_leave` este refuzat direct și lasă documentul neschimbat.

## Siguranță

Un agent trebuie să respecte aceleași reguli ca dumneavoastră. `verify` raportează ce ar bloca post-procesarea, iar `post` refuză și își arată motivele când o operație nu este actualizată, când verificările proprii ale unei operații au găsit ceva nesigur, când simularea găsește o supraașchiere sau când este depășită o limită a mașinii. Un agent nu are nicio posibilitate de a sări peste aceste verificări. Un program post-procesat se probează în continuare în mod obișnuit: examinați-l în vizualizatorul de G-code și probați-l pe mașină (așchiere în gol, frază cu frază, cu corecția de avans redusă) înainte de a așchia materialul. Consultați [Post-procesarea](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Prima verificare

Verificați mai întâi starea serverului CamCraft și lista de instrumente în client. Listarea instrumentelor (`tools/list`) nu necesită nicio cerere către model și niciun apel plătit la un furnizor. Dacă folosiți un prompt pentru agent, furnizorul acestuia poate taxa conversația respectivă:

> Folosește numai serverul CamCraft. Listează instrumentele sale, apoi apelează `list_operation_types` cu `{}`. Raportează tipurile de operații disponibile. Nu importa, nu edita, nu genera, nu salva și nu post-procesa nimic.

Succesul înseamnă o listă de instrumente care nu este goală și un rezultat cu tipurile de operație, parametrii și valorile implicite, nu doar afirmația modelului că s-a conectat. În modul atașat, apelați și `get_job` și comparați amplasarea din răspuns cu fereastra deschisă. Acest apel doar citește. În modul headless, o lucrare independentă goală este normală. Niciuna dintre verificări nu dovedește că un program de prelucrare este sigur. Dacă verificarea eșuează, citiți [Diagnosticarea conexiunii](#connection-diagnostics) înainte de a cere vreo editare.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=ro&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
