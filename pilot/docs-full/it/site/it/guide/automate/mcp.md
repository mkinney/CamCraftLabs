+++
title = "Agenti di IA (MCP)"
description = "Far guidare CamCraft a un agente di IA: configurazione, modalità di esecuzione, strumenti, annullamento e sicurezza."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

CamCraft include un server [Model Context Protocol](https://modelcontextprotocol.io) (MCP). Un agente di IA collegato al server può costruire un lavoro nello stesso modo in cui si farebbe nella finestra: importare un modello, impostare il grezzo, aggiungere utensili e lavorazioni, generare i percorsi dell'utensile, verificarli, eseguire il post-processing del programma NC e annullare ciò che ha fatto. Ogni modifica apportata da un agente esegue lo stesso comando annullabile usato dalla finestra, quindi i controlli e la cronologia di annullamento si comportano in modo identico.

## Avvio del server

Il server fa parte dello strumento a riga di comando:

```
camcraft-cli mcp
```

Comunica in JSON-RPC 2.0 tramite standard input e standard output, un messaggio per riga (il trasporto stdio di MCP), quindi nient'altro viene mai stampato su stdout. Normalmente non lo si esegue a mano: un client MCP lo avvia come processo figlio e comunica con esso.

### Modalità di esecuzione

| Modalità | Avvio | Che cosa viene guidato dall'agente |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Un solo documento tenuto in memoria dal server. Nessuna finestra. |
| **Collegata all'app aperta** | Avviare l'app con `camcraft-ui --mcp-port <port>` (o impostare `CAMCRAFT_MCP_PORT`), poi il client esegue `camcraft-cli mcp --connect 127.0.0.1:<port>` | Il documento nella finestra aperta, in tempo reale: si osserva l'agente al lavoro e i suoi passi finiscono nella cronologia di annullamento della finestra. |

La modalità collegata è disattivata se non la si richiede. L'app resta in ascolto solo sull'indirizzo di loopback (127.0.0.1), serve un client alla volta e, per impostazione predefinita, disconnette un client che non invia alcuna riga completa per 300 secondi. Una sessione `--mcp-port` attiva cede inoltre il posto dopo 30 minuti (o dopo `--mcp-idle-timeout` quando è più lungo) se un altro client è in attesa di connettersi. Un client in coda che ha inviato un messaggio prima di una chiusura regolare conta ancora come in attesa, perché TCP non può distinguere una chiusura regolare da una chiusura del solo lato di scrittura (write-side half-close) che attende una risposta. La porta `0` sceglie una porta libera.

Impostare `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` per un intervallo di inattività più lungo. `CAMCRAFT_MCP_IDLE_TIMEOUT` fornisce lo stesso valore; l'opzione ha la precedenza. Usare un numero intero non negativo di secondi che rientri in un intero senza segno a 64 bit. `0` disattiva la scadenza per inattività, anche dopo l'autenticazione sul collegamento dell'interfaccia utente, e disattiva la cessione della sessione dopo 30 minuti. Una variabile d'ambiente vuota usa il valore predefinito. Un valore non valido interrompe l'avvio con un errore che lo identifica. Il collegamento dell'interfaccia utente richiede comunque un hello valido entro cinque secondi. I limiti di riga, l'uso esclusivo da parte di un solo client e la chiusura restano invariati. Impostare questa opzione sull'app, non sul ponte stdio. Il ponte non si ricollega automaticamente quando l'app chiude una connessione.

<a id="setting-up-an-mcp-client"></a>

### Configurazione di un client MCP

Usare nel client un server **stdio locale**. Il client avvia `camcraft-cli`; non inserire l'indirizzo TCP dell'app come URL HTTP o SSE. La modalità collegata usa comunque la CLI come ponte stdio.

Queste istruzioni sono state verificate sul codice sorgente di CamCraft successivo alla v0.26.0 e sulla documentazione dei client collegata. I menu dei client possono cambiare.

#### Trovare l'eseguibile installato

Usare il percorso completo, non un semplice nome di comando che dipende dal PATH del client. Conservare l'installazione completa, comprese le sue risorse (assets).

| Sistema operativo e installazione | Percorso della CLI | Percorso dell'app per la modalità collegata |
|---|---|---|
| macOS, app spostata in `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Programma di installazione per Windows, cartella predefinita per utente | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Zip portabile per Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB o RPM | `/usr/lib/camcraft/camcraft-cli` (richiamato anche tramite il wrapper `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (richiamato anche tramite il wrapper `/usr/bin/camcraft`) |
| Tarball per Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

Su macOS, una posizione diversa dell'app cambia il prefisso. Il programma di installazione per Windows esegue per impostazione predefinita un'installazione per utente. La sua modalità **all users** propone invece `%ProgramFiles%\camcraft`. Entrambe le cartelle possono essere modificate. Usare la cartella effettiva indicata nella destinazione del collegamento. Espandere `%LOCALAPPDATA%` o `%ProgramFiles%` nel percorso completo prima di inserirlo in una voce del client; queste abbreviazioni nella tabella non sono variabili portabili per i client. Un archivio portabile può essere estratto ovunque. Per AppImage, Flatpak o Snap, usare il meccanismo di avvio di quel pacchetto; non dare per scontato che il suo eseguibile interno abbia il percorso del tarball.

Le cartelle per Windows e Linux richiedono `assets/posts` e `assets/machines` accanto all'eseguibile. Il bundle per macOS le tiene sotto `Contents/Resources/assets`. I collegamenti simbolici all'eseguibile installato sono supportati dalla v0.25.0. Una **copia** del solo file binario non è un'installazione: non è in grado di trovare quelle risorse. Non spostarlo fuori dalla sua cartella.

Gli esempi seguenti usano il percorso per macOS. Prima dell'uso, sostituirlo con il percorso della propria installazione. In JSON, applicare l'escape alle barre rovesciate di Windows, per esempio `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. In TOML, una stringa letterale come `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` non richiede di raddoppiare le barre rovesciate. Non inserire virgolette della shell all'interno di un valore di comando JSON o TOML.

#### Scegliere tra modalità headless e collegata

| Client | Configurazione headless | Configurazione collegata |
|---|---|---|
| Claude Code | `claude mcp add` con l'argomento finale `mcp`, mostrato più avanti | Stesso comando con `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | JSON `mcpServers.camcraft`, `args: ["mcp"]` | Stessa voce con `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | TOML `[mcp_servers.camcraft]`, `args = ["mcp"]` | Stessa tabella con `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | JSON stdio `mcpServers.camcraft`, `args: ["mcp"]` | Stessa voce con `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Per la modalità **collegata**, avviare prima l'app installata. In un Terminale di macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

In Linux, racchiudere tra virgolette allo stesso modo il percorso completo dell'app installata. In Windows PowerShell, usare l'operatore di chiamata e il proprio percorso effettivo, per esempio:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Tenere aperta questa app. Usare la stessa porta nella configurazione del client. Scollegare gli altri client collegati: l'app ne serve uno alla volta. Per la porta `0`, leggere la porta selezionata nel log dell'app e sostituire `7777` qui sotto. La modalità headless non richiede l'app e non condivide il documento né la cronologia degli annullamenti della finestra aperta. Ogni processo headless gestisce il proprio documento in memoria. Salvare esplicitamente il progetto se è necessario conservare le modifiche successive dopo la chiusura del processo.

#### Claude Code

Eseguire **uno** di questi comandi nella shell. Le opzioni prima di `--` appartengono a Claude Code; il comando e gli argomenti dopo di esso appartengono a CamCraft. L'ambito utente memorizza la voce in `~/.claude.json`, per tutti i progetti.

Headless:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Collegato:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

In Windows, usare lo stesso comando con il percorso di un eseguibile Windows tra virgolette. Non anteporre `&` a tale percorso: ad avviarlo è Claude Code, non PowerShell. Per cambiare modalità, rimuovere la vecchia voce con `claude mcp remove --scope user camcraft`, quindi aggiungere l'altra forma. Avviare una nuova sessione di Claude Code. Usare `claude mcp get camcraft` o `/mcp` per controllare lo stato della connessione e le autorizzazioni degli strumenti. Vedere il [riferimento MCP di Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Aprire **Settings > Developer > Edit Config**. Unire la voce `camcraft` all'oggetto `mcpServers` esistente; mantenere gli altri server.

| SO | File di configurazione |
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

Collegato, dopo aver avviato il listener dell'app:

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

Salvare, chiudere completamente Claude Desktop, quindi riaprirlo. Controllare in **Connectors** la presenza degli strumenti di CamCraft. CamCraft di per sé non richiede alcun wrapper Node.js o `npx`. Vedere la [guida alla configurazione di server locali](https://modelcontextprotocol.io/docs/develop/connect-local-servers) ufficiale.

#### Codex

Unire **una** tabella in `~/.codex/config.toml` (o nella configurazione sotto il proprio `CODEX_HOME` personalizzato). Non dichiarare due volte la stessa tabella. Anche il file `.codex/config.toml` di un progetto attendibile può contenere questa voce.

Headless:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Collegato:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Avviare una nuova sessione di Codex. `codex mcp list` mostra i server registrati; usare `/mcp` nel client da terminale per controllare gli strumenti disponibili. Vedere il [riferimento MCP di Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Usare `.cursor/mcp.json` nel progetto, oppure `~/.cursor/mcp.json` per tutti i progetti su questo computer. Unire il server all'oggetto esistente. Queste sono impostazioni locali dell'editor/CLI, non una configurazione di un Cloud Agent ospitato.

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

Collegato:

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

Salvare il file. Controllare il server nelle impostazioni MCP di Cursor, abilitarlo e, se necessario, ricollegarlo. Durante la prima verifica tenere abilitata l'approvazione degli strumenti. Vedere il [riferimento MCP di Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Diagnostica della connessione

| Sintomo | Controllo e intervento |
|---|---|
| Eseguibile non trovato, `ENOENT`, oppure il processo non si avvia | Controllare il percorso completo dall'ambiente del client. Mantenere gli spazi all'interno di un'unica stringa di comando. In Windows usare `camcraft-cli.exe`. Il PATH di un terminale può essere diverso dal PATH di un client desktop. |
| `no posts folder found` o `no machines folder found` | Ripristinare il pacchetto completo. Usare il suo eseguibile installato o un collegamento simbolico, non un binario copiato. Il solo fatto che l'elenco degli strumenti venga restituito correttamente non dimostra che le risorse dei post siano presenti. |
| `camcraft-cli: mcp --connect ...` segnala connessione rifiutata | Avviare prima l'app con `--mcp-port 7777`. Far corrispondere la porta. Non configurare HTTP/SSE. |
| Il client collegato resta in attesa o si disconnette | Scollegare l'altro client. Ricollegarsi dopo il timeout di inattività di cinque minuti. Controllare il log dell'app e il log MCP del client. |
| Nessuno strumento dopo una modifica della configurazione | Controllare la sintassi JSON/TOML, riavviare o ricollegare il client e controllare lo stato del server e le autorizzazioni nel client. |
| Uno strumento rifiuta il percorso di un file | Leggere il motivo indicato nel messaggio. Usare un percorso assoluto sul computer che esegue il server. Controllare l'accesso e le restrizioni dello strumento. In una sessione live, `open_project` e `new_document` rifiutano di sostituire il documento aperto; usare File > Open o File > New nell'app. Non indebolire un rifiuto per far superare un test. |

## Che cosa può fare un agente

Il flusso abituale è `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. La risposta del server al primo messaggio del client lo dice, e `get_job` restituisce l'intero documento in qualsiasi momento. L'elenco aggiornato e autorevole degli strumenti è quello restituito dalla chiamata `tools/list` del client; i gruppi qui sotto sono gli strumenti presenti nell'attuale `main`.

| Area | Strumenti |
|---|---|
| Documento e cronologia | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Guida | `list_tips` |
| Modelli, gruppi di modelli e geometrie condivise | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| Profili DXF e SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Testo da incidere | `insert_text` |
| Lavorazioni veloci (forme definite da quote) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Testo con font a contorno (forme chiuse) | `insert_outline_text` |
| Piazzamenti e spostamenti origine | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Dispositivi portapezzo e bloccaggio del pezzo | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Utensili e portautensili | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materiali e dati di taglio | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Scheda di piazzamento | `export_setup_sheet_pdf` |
| Job di simulazione | `export_sim_job` |
| Corpi e numeri degli utensili | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Componenti e complessi utensile | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Lavorazioni | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Cartelle di serie | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Serie di fori da valori numerici (senza modello) | `add_hole_pattern` |
| Nesting su lamiera (disposizione senza stato) | `nest_sheet` |
| Aggiunta o rimozione di un singolo foro selezionato in un elenco di fori | `add_picked_hole`, `remove_picked_hole` |
| Il piano inclinato (3+2) di una lavorazione piana da una faccia piatta selezionata | `set_tilt_from_face` |
| Selezione della geometria | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generazione, verifica, postprocessamento | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Ispezione nominale Agie | `create_agie_inspection`, `export_agie_inspection` |
| Importazione delle misure della sonda | `import_probe_results` |

Gli strumenti per le schede dei documenti funzionano solo in una finestra live collegata. `list_documents` restituisce ID stabili e identifica la scheda attiva. `activate_document` e `close_document` rifiutano la richiesta mentre un post è in esecuzione o in fase di arresto. Gli altri strumenti MCP agiscono sulla scheda attiva; i cambi di scheda nell'interfaccia grafica non vengono comunicati all'agente. Il lavoro in sospeso attende che la sua scheda sia di nuovo attiva.

Una geometria condivisa è un elenco di selezioni con un nome, che le lavorazioni potranno condividere; per ora le lavorazioni non possono ancora collegarsi a una di esse. `create_shared_geometry` accetta `picks` (ID di `list_features` su modelli di pezzo o profili DXF; le ripetizioni esatte vengono scartate) e un'etichetta facoltativa, e assegna alla geometria una chiave `GeometryN` stabile. Gli strumenti di ridenominazione e di eliminazione accettano la chiave o l'etichetta. La ridenominazione mantiene la chiave e le selezioni; l'eliminazione non tocca alcun modello, e l'annullamento ripristina le selezioni della geometria. Ogni modifica è un unico passo di annullamento, e una selezione non valida, un'etichetta vuota o già in uso o un nome sconosciuto vengono rifiutati con un messaggio che nomina l'elemento, senza alcuna modifica. `list_shared_geometries` è di sola lettura. Le geometrie condivise vengono salvate nel file di progetto; un progetto che ne contiene una non può essere aperto da una build precedente.

`list_tips` restituisce i suggerimenti della guida come dati. È di sola lettura e non modifica né il documento né la cronologia degli annullamenti. Gli stessi quattro suggerimenti si trovano in **Help > Tips** nella finestra, e la pagina iniziale può mostrare un suggerimento sotto le azioni normali. Il suggerimento della pagina iniziale è nascosto mentre è in corso una generazione, un'importazione, un lavoro dell'IA o un precalcolo del grezzo. **Don't show again** viene memorizzato nelle preferenze del singolo utente, e **Help > Tips** resta disponibile e può ripristinare il suggerimento della pagina iniziale. **Show me** apre la pagina della guida relativa a un suggerimento.

`finish_setup_guide` crea un nuovo piazzamento con una sola chiamata. Il suo argomento facoltativo `builtin` o `path` assegna al piazzamento una macchina propria, e il suo argomento facoltativo `post` (nome di un post integrato tra quelli di `list_posts`) gli assegna un postprocessore proprio; se `post` è omesso, il piazzamento segue il post del documento. Una chiamata che imposta un post chiede prima conferma, come per qualsiasi modifica del post.

`list_operation_types` restituisce i parametri di ogni tipo di lavorazione, con i relativi tipi e valori predefiniti; `list_tool_catalog` e `list_holder_library` restituiscono gli utensili e i portautensili integrati che un agente può aggiungere. `list_tool_catalog` accetta un filtro: `kind` (per esempio `"drill"`), un intervallo `min_diameter` / `max_diameter` in mm, `query` (testo contenuto nel nome) e `compact: true` per righe brevi. Il catalogo completo è troppo lungo per il limite di risposta del pannello della chat IA.

`import_model` risponde con `source`, ossia `path` e `sha256` del file a cui è collegato il modello, sia alla prima importazione sia in caso di aggiornamento. Accetta file SolidCraft `.sc` e `.solidcraft`. Un aggiornamento restituisce anche `changes`, rende non aggiornate le lavorazioni del modello e non genera né esegue il postprocessamento. `set_model_link` fa parte del set di strumenti di base che il pannello AI Chat invia a un modello locale.

`turn_part` ruota i pezzi di un piazzamento come fanno le righe di rotazione della pagina Setups. `deg` è costituito da tre angoli attorno a X, Y e Z: i pezzi ruotano **fino a** quegli angoli a partire da come sono modellati oppure, con `by: true`, **di** quegli angoli a partire da dove si trovano ora. `pivot` mantiene sull'origine del sistema di coordinate pezzo il punto del pezzo (`wcs_origin`, il valore predefinito) oppure mantiene al suo posto il centro dell'ingombro dei pezzi (`part_centre`). `setup` indica il nome del piazzamento; se è omesso, viene usato il piazzamento attivo. Una chiamata è un unico passo di annullamento. Viene rifiutata, con un messaggio che nomina il problema, in caso di piazzamento sconosciuto, di `deg` che non è costituito da tre numeri, di un altro pivot, di un piazzamento senza pezzi e di una rotazione che non modifica nulla.

`add_operation` e `edit_operation` accettano `rest.source` con una qualsiasi delle due parole elencate da `list_operation_types`, `entered_tool` o `previous_operations`. Una chiave che il gruppo rest non possiede, come `rest.previous_tool`, viene comunque rifiutata con un messaggio che la nomina.

Per una lavorazione `Drill`, `top_z` è il piano R dei cicli di foratura (dove termina il movimento in rapido e inizia il movimento in avanzamento, non l'imbocco del foro). Per una nuova lavorazione `Drill`, il valore predefinito di `top_z` è 2 mm sopra la sommità del modello (o 2 mm sopra la sommità del grezzo per `add_hole_pattern`). Se si imposta `top_z` sulla sommità di un foro, la generazione e il postprocessamento vengono comunque eseguiti, con una nota `R plane on hole top:`.

Per una lavorazione `Contour`, `add_operation` e `edit_operation` accettano i parametri facoltativi `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, valori predefiniti `0.25`, `1`, `0`) e `finish_feed` (mm/min positivi). Passando `"finish": {}` si abilita la sequenza con i valori predefiniti, `"finish": null` la rimuove, `"finish_feed": null` annulla l'override dell'avanzamento, in modo che le passate di finitura e le passate ripetute senza incremento (spring pass) ereditino `feed`, e omettendo una delle due chiavi si conserva il suo valore attuale.

`add_accessory` accetta `preset` per una ganascia tenera, una delle nove misure standard (vedere [Bloccaggio del pezzo](@/guide/set-up/workholding.md)). `add_accessory` e `set_accessory` accettano `bolt_centres`, `screw` e `material` per una ganascia tenera; `null` cancella i centri dei bulloni o la vite. Un preset sconosciuto, un `preset` su un altro tipo di accessorio e un materiale sconosciuto vengono rifiutati con un messaggio che li nomina.

### Riferimento degli strumenti e prompt per modelli locali

`camcraft-cli mcp reference` stampa una tabella Markdown di tutti gli strumenti, con i relativi argomenti e la descrizione completa. Legge la stessa tabella di `tools/list`, quindi è sempre aggiornata. `camcraft-cli mcp prompt` stampa un prompt compatto per un modello locale (per esempio tramite Ollama, LM Studio o `llama-server`): le regole di lavoro, poi una riga per ogni strumento. Il preset Local Prompt-JSON del pannello AI Chat invia le stesse regole.

### Allineamento e origini

`align_part_cylinder` accetta un `pick` di una parete cilindrica ottenuto da `list_features`. Scegliere `target: "x"`, `"y"` o `"z"` (il valore predefinito è Z). Il parametro facoltativo `flip` inverte l'asse; `angle_deg` ruota il pezzo allineato attorno ad esso. Questo modifica l'allineamento del pezzo, non il sistema di coordinate pezzo.

`place_setup_origin` mantiene la rotazione del sistema di coordinate pezzo. Impostare `source` su `model_box` o `stock_box`, con `point: "corner"` o `"centre"`. Usare `source: "vertex"` con un `pick` di un vertice per posizionare l'origine su un elemento geometrico del modello. Entrambi gli strumenti accettano un `setup` indicato per nome; se viene omesso, si usa il piazzamento attivo. Ogni modifica è un solo passo di annullamento.

### Opzioni del post

`get_post_options {}` legge le opzioni del documento. Indicare `setup` per leggere le opzioni risolte di un piazzamento indicato per nome e lo stato `follows_document`. `set_post_options` usa la stessa destinazione esplicita: senza `setup` modifica il documento, anche quando è attivo un altro piazzamento. I campi omessi mantengono i valori attuali.

Per esempio, `set_post_options {"setup":"Finish","per_op":true}` assegna a Finish opzioni proprie. `set_post_options {"setup":"Finish","follow":true}` fa sì che torni a seguire il documento. Non combinare `follow: true` con i campi delle opzioni. Le opzioni includono `skip_stops`, `per_op`, `threading` (`g32` o `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` e `explain`. Leggere `tools/list` per i valori accettati.

`detect_holes` segnala nel campo `skipped` i fori che non crea: leggerlo prima di presumere che ogni foro sia diventato una lavorazione. Una lavorazione Bore rifiutata non viene sostituita tacitamente da una lavorazione Drill. Con `model`, ogni foro ha un `floor`: `through`, `confirmed` o `unresolved` (uno sbocco nel vuoto, non un fondo).

### Simulazione NC esterna

`simulate_gcode` è disponibile tramite MCP headless su stdio locale. Fornire un file normale locale UTF-8 attendibile che si trovi sotto la directory di lavoro del server. Il controllo del percorso del file è una convenzione per input attendibili. Una voce di directory può cambiare tra il controllo e l'apertura. I file sono limitati a 16 MiB e a un budget del parser di 100,000 (centomila) movimenti. I cicli fissi contano in base alla loro espansione stimata, prima di essere eseguiti. Passare `path` e la posizione effettiva `initial_position_mm` come `[X, Y, Z]` nel sistema di riferimento pezzo del primo movimento. Usare `tool_map` per associare un numero utensile del programma a un utensile del documento, per esempio `{"7":"EM-0400-2FL"}`. Gli altri numeri T usano i numeri utensile del documento. Fornire `setup` per selezionare un piazzamento indicato per nome, oppure ometterlo per usare il piazzamento attivo. Il valore predefinito di `dialect` è `rs274`. Vedere `tools/list` per i dialetti ISO G-code di fresatura supportati. PICOMAX Klartext non rientra nell'ambito di questo strumento.

La risposta include il numero di sezioni e di movimenti, il grezzo campionato e lo scostamento quando il piazzamento ha un obiettivo. I rilievi riportano i numeri di riga del sorgente, quando disponibili. I problemi e le note relativi all'intero programma descrivono controlli che non hanno una riga sorgente o che non è stato possibile eseguire. I dispositivi portapezzo sono valutati in base alle loro mesh chiuse, come in `verify`, quindi un utensile può passare attraverso lo spazio vuoto di una morsa da macchina utensile. Un dispositivo portapezzo senza mesh chiusa è valutato in base al suo parallelepipedo di ingombro. Il report lascia invariati il documento e le lavorazioni generate.

### Script dei post

`list_posts {}` elenca i post integrati e i file `.cps` dell'utente. Ogni riga indica i tipi di macchina supportati, le unità del programma, l'estensione del file e le opzioni dichiarate. `select_post {"post":"Haas"}` seleziona il post del documento in un solo passo di annullamento. Indicare il percorso di un file `.cps` per uno script personalizzato oppure `null` per quello predefinito.

`preview_post` esegue uno script e restituisce il testo del programma senza scrivere alcun file. Indicare `source` o `path`, e un `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Omettere `sample` per usare le lavorazioni del documento e le relative macchine montate. Indicare `machine` solo per un sample. Un errore dello script restituisce `ok: false` e la riga dell'errore, contata a partire da uno. `findings` fornisce gli avvisi nella stessa forma dei risultati di `verify`.

Quando il gate del programma o un avviso rifiuta `post` o `preview_post`, la risposta mantiene il proprio testo e aggiunge un contenuto strutturato: `reason` (lo stesso testo) e `findings`, nella stessa forma dei risultati di `verify`. Un `post` scritto elenca i propri avvisi in `findings`.

`save_post_script {"file":"my-post","source":"..."}` salva in `CAMCRAFT_POSTS`, oppure in `camcraft/posts` nella cartella dei dati utente. Indicare un nome di file semplice. Usare `"overwrite": true` per sostituire un file esistente. L'app in esecuzione chiede conferma prima di salvare o selezionare un post. Avviare il server headless (`camcraft-cli mcp`) con `--allow-post-save` per abilitare il salvataggio.

`get_readback {}` esegue il post montato del documento senza scrivere alcun file. Può controllare un solo programma del post integrato Heidenhain Klartext in un sistema di riferimento supportato. Il report informativo fornisce `verdict`, `blocks_post`, `findings` e il numero di rilievi omessi (`more`). Ogni rilievo indica una regola, la gravità, la riga del programma o `null`, e un messaggio. Per un output non supportato, il verdetto è `not-checked` e il report ne indica il motivo. Se il post rifiuta il programma, lo strumento restituisce quel rifiuto. La risposta di `post` include un report `readback` per il programma che ha scritto, anche quando si usa una sostituzione del post.

<a id="agie-nominal-inspection"></a>

### Ispezione nominale Agie

Montare il template Classic 2S sul piazzamento attivo. Posizionare un DXF sulla faccia superiore di un parallelepipedo di riferimento da 10 mm e impostare l'origine Z del pezzo sulla sua sommità. Usare `list_features` per identificare la catena chiusa. Passare a `create_agie_inspection` il suo ID, il nome del disegno, il nome della lavorazione, l'utensile a filo da 0.25 mm e il centro del foro da 3 mm. Le coordinate di partenza sono coordinate XY globali in millimetri. La lavorazione non ha alcuna condizione di lavorazione e può essere salvata e riaperta.

Chiamare `export_agie_inspection` con il nome della lavorazione salvata e una nuova directory. L'ultima parte del nome della directory fornisce il nome base DOS del file, in maiuscolo. L'equivalente da CLI è `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Il modulo di creazione nell'app desktop si trova in **Setup → Post → Agie nominal inspection**. Selezionare la lavorazione salvata per usare **Export Agie inspection setup**.

Importare la geometria ISO e mantenere il relativo SBR accanto all'SBL durante l'importazione dello script. Creare un nuovo pezzo e verificare che i passi di lavoro siano zero. Il pezzo nativo ha lunghezza e larghezza pari a zero perché le dimensioni XY fisiche del grezzo sono sconosciute. Il contorno usa il riferimento pezzo (origine) del progetto. La Z fisica del grezzo e la corsa senza limiti macchina dichiarati restano non verificate. Il lavoro seleziona l'attacco perpendicolare predefinito del controllo. Il bloccaggio, le traiettorie effettive di ingresso e di uscita e le impostazioni di erosione effettive restano non verificati.

Sul Classic 2S offline, il controllo formale del lavoro segnala una tecnologia non definita (`Technologie: te definiëren`). Il controllo dell'intero pezzo segnala inoltre che le sue quote sono troppo piccole (`Dimensions X, Y, Z: Waarde te laag`), perché il pezzo di ispezione registra zero per la lunghezza e la larghezza sconosciute.

### Job di simulazione

`export_sim_job` scrive il job di simulazione di un piazzamento in una `directory` nuova o vuota; `setup` è necessario quando il progetto ne ha più di uno. È la stessa esportazione di [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), dove sono elencati i file e i rifiuti. Non modifica alcun documento.

### Librerie utensili e tabelle utensili della macchina

`import_tool_library` e `export_tool_library` accettano i file `.camtools` nativi, oltre alle tabelle utensili `.csv` di Tormach PathPilot e alle librerie `.TCM` di Hurco WinMax. Passare i parametri facoltativi `format` (`"auto"`, `"camtools"`, `"pathpilot"` o `"hurco"`) e `units` (`"mm"` o `"inch"`; per le tabelle del controllo il valore predefinito sono le unità del documento). Un'esportazione Hurco `.TCM` rifiuta un utensile il cui portautensile non dichiara la lunghezza di calibro (un profilo disegnato, un corpo importato, una pila di componenti): esportare un utensile di questo tipo in `.camtools`. Vedere [Utensili e librerie utensili](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) per la corrispondenza dei campi e i rifiuti.

### Componenti e complessi utensile

Un utensile a inserti può essere costruito a partire da componenti: un portautensile o adattatore, un corpo fresa con sedi per inserti e un inserto. `list_tool_components` elenca i componenti integrati, la libreria di componenti personale e i componenti del documento. Con `compatible_with` mantiene solo i componenti che hanno un accoppiamento compatibile con un componente dato, per esempio i corpi fresa che accettano un determinato inserto. `set_tool_assembly` impila i componenti del documento su un utensile, e il diametro dell'utensile, il raggio di arrotondamento sugli spigoli e il corpo del portautensile derivano da questa pila. `get_tool_assembly` rilegge la pila. `upsert_tool_component` modifica un componente condiviso, e ogni utensile costruito con esso cambia nello stesso passo di annullamento. `set_tool_component_mesh` assegna a un componente il suo corpo da un file STEP, STL o OBJ, posizionato tramite il suo sistema di riferimento di montaggio, come corpo per il montaggio su mandrino o come corpo di utensile per tornio. `edit_user_holder` modifica un portautensile in base alla sua forma (conicità, sistema di serraggio, foro, lunghezza di calibro, naso e diametro massimo), come fa il modulo del portautensile, in un solo passo di annullamento. `sync_tool_component` porta nel documento la copia di un componente presente nella libreria. `save_library_component` e `delete_library_component` modificano il file della libreria di componenti personale. Sono modifiche di file e non si possono annullare. I componenti integrati sono di sola lettura.

### Generazione in background e annullamento

In modalità **Headless** (`camcraft-cli mcp`), `generate` viene eseguito su un thread di lavoro in background (una lavorazione alla volta, nell'ordine del programma, per `generate {}` senza nomi, saltando le lavorazioni già aggiornate o rimosse prima del loro turno). La modalità collegata (`--connect`) resta sincrona.

Una lavorazione rifiutata non arresta un `generate` senza nomi: ogni lavorazione successiva viene comunque generata, e ogni generazione è un passo reale e annullabile, come nell'app. La chiamata risponde poi con un errore che indica il nome di ogni lavorazione rifiutata, una riga ciascuna nell'ordine del programma, e un'ultima riga `generated: A, B` con le lavorazioni che ha effettivamente generato. Un `generate` con nomi rigenera le lavorazioni indicate, qualunque sia il loro stato. `cam.generate()` in uno script funziona allo stesso modo. Per ricostruire tutte le lavorazioni, aggiornate o no, vedere [Rigenera tutto](@/guide/automate/mcp-regenerate-all.md).

Mentre è in esecuzione un worker `generate` headless:

- Le altre chiamate rispondono immediatamente sul thread della sessione, quindi le risposte JSON-RPC possono arrivare in un ordine diverso da quello delle richieste (abbinate tramite `id`).
- `get_job` legge immediatamente il documento in uso e riporta lo stato attuale della lavorazione (`"never"` o `"stale"`) finché il worker non termina e inserisce la traiettoria nel documento (`"ok"`).
- `save_project` risponde immediatamente e scrive il documento nel suo stato attuale, senza il percorso dell'utensile non ancora inserito (continuano a valere le normali regole di `overwrite` per i file di sola lettura e non aggiornati).
- Un secondo `generate` viene rifiutato mentre un worker è attivo, anche mentre un worker annullato si sta ancora arrestando (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` e `new_document` vengono rifiutati mentre un worker è in esecuzione (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- È consentito modificare la lavorazione di destinazione, o annullarne le modifiche, mentre il suo worker è in esecuzione, ma quando il worker termina CamCraft controlla che la lavorazione e la traiettoria in cache corrispondano ancora a ciò che era stato predisposto; se sono cambiate, il risultato viene scartato e `generate` risponde con un errore (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- L'eliminazione della lavorazione di destinazione mentre il suo worker è in esecuzione (`delete_operation`, un `undo` della sua aggiunta o una ridenominazione) arresta la generazione. La chiamata che l'ha rimossa risponde per prima. Poi `generate` risponde subito con un errore (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), con una riga `not generated: A, B` per le lavorazioni in coda che lascia non generate. Il worker viene annullato come descritto sotto e libera il suo posto quando raggiunge il successivo punto di annullamento.
- L'invio della notifica JSON-RPC `notifications/cancelled` con `{ "requestId": <id> }` annulla un `generate` headless corrispondente: le lavorazioni ancora in coda vengono tolte dalla coda, non viene inviata alcuna risposta per la notifica né per l'id della richiesta annullata, e qualsiasi risultato in corso di elaborazione viene scartato senza toccare il documento né la cronologia di annullamento. I generatori che lo supportano controllano in modo cooperativo la richiesta di annullamento per fermarsi in anticipo e liberare il posto del worker: la sequenza di livelli della tasca in 3D Pocket e gli anelli waterline a ogni livello Z, la famiglia raster (Parallel, Scallop, Blend e Swarf) alla riga successiva, il loft Morph al livello successivo, le passate Pencil e Corner allo spigolo o al tratto successivo, il controllo di gambo e portautensile del verificatore a ogni altezza di taglio, e i punti di confine all'avvio e dopo la fase del materiale residuo di un processo di generazione. Un generatore annullato non restituisce alcun percorso dell'utensile. Le altre passate completano il passo corrente prima di liberare il posto, quindi un secondo `generate` può essere rifiutato per un certo tempo. Alla fine del file (EOF) sullo standard input, il server attende che un worker attivo non annullato termini e scriva la sua risposta prima di chiudersi.

### Nesting su lamiera

`nest_sheet` dispone pezzi 2D su lamiere rettangolari e risponde con il layout come proposta senza stato: i posizionamenti per ogni lamiera, i conteggi e l'utilizzo, e i pezzi non posizionati con il motivo indicato dal solutore. Ogni posizionamento riporta `tx`, `ty`, `angle_deg` e `mirrored`. Applicali in questo ordine: specchia la X (da `x` a `-x`) quando `mirrored` è impostato, poi ruota in senso antiorario di `angle_deg` attorno all'origine delle coordinate del pezzo, poi sposta di `tx` e `ty`. Per un pezzo specchiato a 90 o 270 gradi, un ordine diverso dà una posizione diversa.

## Sessione di esempio

Ogni chiamata è una `tools/call`; le risposte riportate sotto sono abbreviate.

1. `import_model { "path": "bracket.step" }` - il modello viene aggiunto al documento.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - grezzo per il piazzamento attivo. Un parallelepipedo o un cilindro mantiene la posizione del grezzo a parallelepipedo o cilindrico del piazzamento (per esempio dopo `fit_stock`); indica `origin` ([x, y, z], mm) per posizionarlo. Un piazzamento ancora senza grezzo, o con un grezzo ricavato da un modello, parte dall'origine. Un grezzo ricavato da un modello è posizionato sul suo modello e rifiuta `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - l'utensile viene aggiunto al documento.
4. `list_operation_types {}`, poi `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - una lavorazione inizializzata con i valori predefiniti del suo tipo. Non è ancora generata.
5. `generate {}` - percorsi dell'utensile per ogni lavorazione non aggiornata.
6. `verify {}` - i rilievi per ogni lavorazione e il controllo a livello di programma che autorizza il post; `"ok"` è true solo quando un post verrebbe scritto.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - i nomi dei file scritti, oppure i motivi del rifiuto.
8. `undo {}` - annulla l'ultima modifica se il risultato non è quello che volevi.

## Il pannello AI Chat

La finestra ha un pannello agganciabile per dialogare con un modello di IA senza uscire dall'applicazione. Aprilo da **View > Panels > AI Chat**; si apre accanto a Properties. Chiama gli stessi strumenti MCP di un agente esterno, quindi ogni modifica è un comando annullabile con gli stessi controlli.

Che cosa offre il pannello:

- **Provider** e **Model**. I provider sono Anthropic (Cloud), OpenAI (modelli ChatGPT), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON e Local Q&A (Read-Only). **Choose model** elenca i modelli del provider. Le righe sottostanti indicano dove viene eseguito il provider e che cosa può fare il modello.
- **Offline only** rifiuta qualsiasi preimpostazione cloud prima che venga inviato qualcosa.
- **Attach selection** invia la selezione corrente insieme al prompt. È disattivato finché non lo spunti. **Attach screenshot** è disabilitato: il pannello segnala che la cattura di schermate della vista non è disponibile.
- Una casella **Prompt** con **Send** e **Cancel**. Ogni strumento chiamato dal modello compare come una scheda con il suo stato.
- Un modello dotato di strumenti esegue direttamente la maggior parte di essi, ma chiede prima conferma per uno strumento che esegue il post, elimina qualcosa (ogni strumento `delete_`), sostituisce il documento, legge o scrive un file (qualsiasi chiamata con un `path` o un `output`), oppure cambia la macchina, il post, il trunnion, il lavoro su pannello, la modalità pezzo nel mandrino o il limite nominale del bloccaggio del pezzo. Esempi: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** e **load_machine**. Un modello locale senza strumenti, e **Local Prompt-JSON**, chiedono conferma prima di ogni strumento che modifica il documento. **Local Q&A (Read-Only)** non esegue alcuno strumento e mostra un banner. La richiesta di conferma mostra **Confirmation required**, lo strumento e i suoi argomenti, con **Allow** e **Deny**. Deny comunica al modello che l'utente ha rifiutato.
- **Undo Turn** annulla con un solo clic tutte le modifiche di un turno di chat. È disabilitato, e rifiuta di farlo, dopo che hai apportato a mano una modifica successiva.

Il pannello desktop nativo si collega ai provider cloud e a Ollama in locale. Le chiavi provengono prima dalle variabili d'ambiente, oppure dal portachiavi del sistema operativo tramite **Set API key...** nel pannello. Tutte le preimpostazioni locali del pannello usano Ollama, e il pannello non ha un campo per l'endpoint. Consulta [Usare l'IA con CamCraft](@/guide/automate/ai.md) per la configurazione dei provider, i client esterni, i limiti attuali e quattro attività CAM svolte per esteso.

## Annulla e ripristina

Ogni strumento che apporta modifiche costituisce un passo di annullamento, e `undo` / `redo` percorrono la stessa cronologia di Ctrl+Z / Ctrl+Y. Nella modalità collegata si tratta della cronologia della finestra aperta, quindi puoi annullare a mano un passo di un agente, e l'agente può annullare i tuoi.

## Richieste rifiutate

Uno strumento che non può fare ciò che gli è stato chiesto risponde con un errore che indica il nome dello strumento e il motivo, per esempio `edit_operation: ...`, e il documento resta invariato. Un argomento che lo strumento non conosce viene rifiutato anziché ignorato, quindi un errore di battitura non viene mai interpretato come un'esecuzione riuscita. Valgono gli stessi motivi indicati dalla finestra: vedi [Leggere un rifiuto](@/guide/reference/refusals.md). Un guasto interno imprevisto viene intercettato e segnalato come rifiuto; non termina la sessione.

Un `save_project` sopra l'ultimo file aperto o salvato viene rifiutato quando quel file su disco è cambiato dopo che la sessione lo ha aperto o salvato. Per esempio, lo ha scritto una seconda finestra di CamCraft, un `git pull` o un collega in una cartella condivisa. L'errore indica il nome del file. Salva in un percorso diverso, oppure richiama lo strumento con `overwrite: true` per sostituire il file. Nella finestra, Save mostra una richiesta di conferma per lo stesso caso.

Alcune modifiche riescono con un campo `warning` di primo livello anziché con un rifiuto. Per una tasca **2D Pocket**, `add_operation`, `edit_operation`, `set_tool` e `set_operation_area` includono `"warning"` quando l'utensile non ha alcuna posizione all'interno dell'esatta regione in cui `generate` eseguirà il taglio (dopo aver sottratto il raggio dell'utensile e `stock_to_leave`), avvisando che `generate` la rifiuterà perché più stretta dell'utensile. Al contrario, un `edit_operation` di una **Slot** che modifica `width`, `stock_to_leave` o `floor_radius` in modo che l'utensile risulti più largo di `width - 2 * stock_to_leave` viene rifiutato del tutto e lascia il documento invariato.

## Sicurezza

Un agente è soggetto alle tue stesse regole. `verify` segnala che cosa bloccherebbe il post, e `post` rifiuta indicando i motivi quando una lavorazione non è aggiornata, i controlli propri di una lavorazione hanno rilevato qualcosa di non sicuro, la simulazione trova un sovrataglio (gouge) o viene superato un limite della macchina. Un agente non ha alcun modo di saltare questi controlli. Un programma generato dal post va comunque collaudato nel modo consueto: esaminalo nel visualizzatore G-code e provalo sulla macchina (taglio a vuoto, blocco singolo, override dell'avanzamento ridotto) prima di tagliare il materiale. Vedi [Post-processing](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Prima verifica

Controlla prima lo stato del server CamCraft nel client e l'elenco degli strumenti. L'elencazione degli strumenti (`tools/list`) non richiede alcuna richiesta al modello né una chiamata a un provider a pagamento. Se usi un prompt per l'agente, il suo provider può addebitare quella conversazione:

> Usa solo il server CamCraft. Elenca i suoi strumenti MCP, poi chiama `list_operation_types` con `{}`. Riporta i tipi di lavorazione disponibili. Non importare, modificare, generare, salvare né eseguire il post di nulla.

L'esito è positivo se ottieni un elenco di strumenti non vuoto e un risultato con i tipi di lavorazione, i parametri e i valori predefiniti, non solo la dichiarazione del modello di essersi connesso. Nella modalità collegata, chiama anche `get_job` e confronta il suo piazzamento con la finestra aperta. Questa operazione è di sola lettura. Nella modalità headless, un lavoro indipendente vuoto è normale. Nessuno dei due controlli dimostra che un programma di lavorazione sia sicuro. Se il controllo non riesce, leggi [Diagnostica della connessione](#connection-diagnostics) prima di chiedere qualsiasi modifica.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=it&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
