+++
title = "KI-Agenten (MCP)"
description = "Einen KI-Agenten CamCraft steuern lassen: Einrichtung, Betriebsmodi, Werkzeuge, Rückgängig und Sicherheit."
weight = 2
aliases = ["guide/mcp/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

CamCraft enthält einen [Model-Context-Protocol](https://modelcontextprotocol.io)-Server (MCP). Ein damit verbundener KI-Agent kann einen Auftrag auf dieselbe Weise aufbauen wie Sie im Fenster: ein Modell importieren, das Rohteil festlegen, Werkzeuge und Arbeitsgänge hinzufügen, Werkzeugbahnen erzeugen, sie verifizieren, das NC-Programm mit dem Postprozessor ausgeben und rückgängig machen, was er getan hat. Jede Änderung eines Agenten führt denselben rückgängig machbaren Befehl aus, den auch das Fenster verwendet, sodass sich die Prüfungen und der Rückgängig-Verlauf identisch verhalten.

## Den Server starten

Der Server ist Teil des Kommandozeilenwerkzeugs:

```
camcraft-cli mcp
```

Er spricht JSON-RPC 2.0 über die Standardeingabe und -ausgabe, eine Nachricht pro Zeile (der stdio-Transport von MCP), sodass nie etwas anderes auf stdout ausgegeben wird. Normalerweise starten Sie ihn nicht von Hand: Ein MCP-Client startet ihn als Kindprozess und kommuniziert mit ihm.

### Betriebsmodi

| Modus | Start | Was der Agent steuert |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Ein Dokument, das der Server im Speicher hält. Kein Fenster. |
| **Mit der geöffneten App verbunden** | Starten Sie die App mit `camcraft-ui --mcp-port <port>` (oder setzen Sie `CAMCRAFT_MCP_PORT`), dann führt der Client `camcraft-cli mcp --connect 127.0.0.1:<port>` aus | Das Dokument im geöffneten Fenster, live: Sie sehen dem Agenten bei der Arbeit zu, und seine Schritte landen im Rückgängig-Verlauf des Fensters. |

Der verbundene Modus ist ausgeschaltet, sofern Sie ihn nicht anfordern. Die App lauscht nur auf der Loopback-Adresse (127.0.0.1), bedient jeweils nur einen Client und trennt standardmäßig einen Client, der 300 Sekunden lang keine vollständige Zeile sendet. Eine aktive `--mcp-port`-Sitzung wird außerdem nach 30 Minuten freigegeben (oder nach `--mcp-idle-timeout`, wenn dieser Wert länger ist), wenn ein anderer Client auf die Verbindung wartet. Ein Client in der Warteschlange, der vor einem sauberen Schließen eine Nachricht gesendet hat, zählt weiterhin als wartend, weil TCP ein sauberes Schließen nicht von einem halben Schließen der Schreibseite unterscheiden kann, das auf eine Antwort wartet. Port `0` wählt einen freien Port.

Setzen Sie `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` für ein längeres Leerlauffenster. `CAMCRAFT_MCP_IDLE_TIMEOUT` liefert denselben Wert; die Option hat Vorrang. Verwenden Sie nicht negative ganze Sekunden, die in eine vorzeichenlose 64-Bit-Ganzzahl passen. `0` deaktiviert den Ablauf bei Leerlauf, auch nach der Authentifizierung auf der UI-Verbindung, und deaktiviert die Freigabe der Sitzung nach 30 Minuten. Bei einer leeren Umgebungsvariablen gilt der Standardwert. Ein ungültiger Wert bricht den Start mit einer Fehlermeldung ab, die den Fehler benennt. Die UI-Verbindung verlangt weiterhin ein gültiges Hello innerhalb von fünf Sekunden. Die Zeilengrenzen, die Belegung durch nur einen Client und das Herunterfahren bleiben unverändert. Setzen Sie diese Option bei der App, nicht bei der stdio-Brücke. Die Brücke verbindet sich nicht automatisch neu, wenn die App eine Verbindung schließt.

<a id="setting-up-an-mcp-client"></a>

### Einen MCP-Client einrichten

Verwenden Sie in Ihrem Client einen **lokalen stdio**-Server. Der Client startet `camcraft-cli`; geben Sie die TCP-Adresse der App nicht als HTTP- oder SSE-URL ein. Auch der verbundene Modus verwendet die CLI als stdio-Brücke.

Diese Anleitung wurde mit dem CamCraft-Quellcode nach v0.26.0 und der verlinkten Client-Dokumentation abgeglichen. Die Menüs der Clients können sich ändern.

#### Die installierte ausführbare Datei finden

Verwenden Sie den vollständigen Pfad, nicht einen bloßen Befehl, der vom PATH des Clients abhängt. Behalten Sie die vollständige Installation einschließlich ihrer Assets.

| Betriebssystem und Installation | CLI-Pfad | App-Pfad für den verbundenen Modus |
|---|---|---|
| macOS, App nach `/Applications` verschoben | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows-Installationsprogramm, Standardordner pro Benutzer | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Portable Windows-ZIP-Datei | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB oder RPM | `/usr/lib/camcraft/camcraft-cli` (auch über den Wrapper `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (auch über den Wrapper `/usr/bin/camcraft`) |
| Linux-Tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

Unter macOS ändert ein anderer Speicherort der App das Präfix. Das Windows-Installationsprogramm installiert standardmäßig pro Benutzer. Sein Modus **all users** schlägt stattdessen `%ProgramFiles%\camcraft` vor. Beide Ordner können geändert werden. Verwenden Sie den tatsächlichen Ordner aus dem Ziel der Verknüpfung. Erweitern Sie `%LOCALAPPDATA%` oder `%ProgramFiles%` zum vollständigen Pfad, bevor Sie ihn in einen Client-Eintrag eintragen; diese Abkürzungen in der Tabelle sind keine portablen Client-Variablen. Ein portables Archiv kann an einen beliebigen Ort entpackt werden. Verwenden Sie bei AppImage, Flatpak oder Snap den Startmechanismus des jeweiligen Pakets; gehen Sie nicht davon aus, dass dessen interne ausführbare Datei den Pfad aus dem Tarball hat.

Die Windows- und Linux-Ordner benötigen `assets/posts` und `assets/machines` neben der ausführbaren Datei. Das macOS-Bundle bewahrt sie unter `Contents/Resources/assets` auf. Symbolische Links auf die installierte ausführbare Datei werden seit v0.25.0 unterstützt. Eine **Kopie** der Binärdatei allein ist keine Installation: Sie kann diese Assets nicht finden. Verschieben Sie sie nicht aus ihrem Ordner.

Die folgenden Beispiele verwenden den macOS-Pfad. Ersetzen Sie ihn vor der Verwendung durch Ihren Installationspfad. Maskieren Sie in JSON die Windows-Backslashes, zum Beispiel `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. In TOML braucht ein Literal-String wie `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` keine verdoppelten Backslashes. Setzen Sie keine Shell-Anführungszeichen in einen JSON- oder TOML-Befehlswert.

#### Headless oder verbunden wählen

| Client | Headless-Konfiguration | Konfiguration für den verbundenen Modus |
|---|---|---|
| Claude Code | `claude mcp add` mit dem letzten Argument `mcp`, siehe unten | Derselbe Befehl mit `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | Derselbe Eintrag mit `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | Dieselbe Tabelle mit `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | Derselbe Eintrag mit `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Für den **verbundenen** Modus starten Sie zuerst die installierte App. In einem macOS-Terminal:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Setzen Sie unter Linux den vollständigen Pfad der installierten App auf dieselbe Weise in Anführungszeichen. Verwenden Sie in Windows PowerShell den Aufrufoperator und Ihren tatsächlichen Pfad, zum Beispiel:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Lassen Sie diese App geöffnet. Verwenden Sie in der Client-Konfiguration denselben Port. Trennen Sie andere verbundene Clients: Die App bedient immer nur einen. Lesen Sie bei Port `0` den gewählten Port aus dem Protokoll der App ab und ersetzen Sie unten `7777`. Der Headless-Modus benötigt keine App und teilt weder das Dokument noch den Rückgängig-Verlauf des geöffneten Fensters. Jeder Headless-Prozess hält sein eigenes Dokument im Arbeitsspeicher. Speichern Sie das Projekt ausdrücklich, wenn Sie spätere Änderungen nach dem Beenden des Prozesses behalten müssen.

#### Claude Code

Führen Sie **einen** dieser Befehle in Ihrer Shell aus. Die Optionen vor `--` gehören zu Claude Code; der Befehl und die Argumente danach gehören zu CamCraft. Der Benutzerbereich (User Scope) speichert den Eintrag projektübergreifend in `~/.claude.json`.

Headless:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Verbunden (Attached):

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Verwenden Sie unter Windows denselben Befehl mit dem Pfad der Windows-Programmdatei in Anführungszeichen. Stellen Sie diesem Pfad kein `&` voran: Claude Code startet ihn, nicht PowerShell. Um den Modus zu wechseln, entfernen Sie den alten Eintrag mit `claude mcp remove --scope user camcraft` und fügen Sie dann die andere Form hinzu. Starten Sie eine neue Claude-Code-Sitzung. Verwenden Sie `claude mcp get camcraft` oder `/mcp`, um den Verbindungsstatus und die Werkzeugberechtigungen zu prüfen. Siehe die [MCP-Referenz zu Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Öffnen Sie **Settings > Developer > Edit Config**. Fügen Sie den Eintrag `camcraft` in das vorhandene Objekt `mcpServers` ein; behalten Sie Ihre anderen Server.

| Betriebssystem | Konfigurationsdatei |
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

Verbunden (Attached), nach dem Start des Listeners der App:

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

Speichern Sie, beenden Sie Claude Desktop vollständig und öffnen Sie es dann erneut. Prüfen Sie unter **Connectors**, ob die CamCraft-Werkzeuge vorhanden sind. CamCraft selbst benötigt keinen Node.js- oder `npx`-Wrapper. Siehe die offizielle [Anleitung zur Einrichtung lokaler Server](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Fügen Sie **eine** Tabelle in `~/.codex/config.toml` ein (oder in die Konfiguration unter Ihrem benutzerdefinierten `CODEX_HOME`). Deklarieren Sie dieselbe Tabelle nicht zweimal. Auch die `.codex/config.toml` eines vertrauenswürdigen Projekts kann diesen Eintrag enthalten.

Headless:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Verbunden (Attached):

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Starten Sie eine neue Codex-Sitzung. `codex mcp list` zeigt die registrierten Server an; verwenden Sie `/mcp` im Terminal-Client, um die verfügbaren Werkzeuge zu prüfen. Siehe die [MCP-Referenz zu Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Verwenden Sie `.cursor/mcp.json` im Projekt oder `~/.cursor/mcp.json` für alle Projekte auf diesem Computer. Fügen Sie den Server in das vorhandene Objekt ein. Dies sind lokale Editor-/CLI-Einstellungen, keine Einrichtung eines gehosteten Cloud Agent.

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

Verbunden (Attached):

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

Speichern Sie die Datei. Prüfen Sie den Server in den MCP-Einstellungen von Cursor, aktivieren Sie ihn und verbinden Sie ihn bei Bedarf neu. Lassen Sie die Werkzeugfreigabe während der ersten Prüfung aktiviert. Siehe die [MCP-Referenz zu Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Verbindungsdiagnose

| Symptom | Prüfung und Maßnahme |
|---|---|
| Programmdatei nicht gefunden, `ENOENT` oder Prozess startet nicht | Prüfen Sie den vollständigen Pfad aus der Umgebung des Clients. Behalten Sie Leerzeichen innerhalb einer einzigen Befehlszeichenfolge. Verwenden Sie unter Windows `camcraft-cli.exe`. Der PATH eines Terminals kann vom PATH eines Desktop-Clients abweichen. |
| `no posts folder found` oder `no machines folder found` | Stellen Sie das vollständige Paket wieder her. Verwenden Sie dessen installierte Programmdatei oder einen symbolischen Link, keine kopierte Binärdatei. Eine erfolgreich abgerufene Werkzeugliste allein beweist nicht, dass die Dateien der Postprozessoren vorhanden sind. |
| `camcraft-cli: mcp --connect ...` meldet, dass die Verbindung abgelehnt wurde | Starten Sie zuerst die App mit `--mcp-port 7777`. Stimmen Sie den Port ab. Konfigurieren Sie kein HTTP/SSE. |
| Verbundener Client wartet oder trennt die Verbindung | Trennen Sie den anderen Client. Verbinden Sie erneut nach der Leerlauf-Zeitüberschreitung von fünf Minuten. Prüfen Sie das Protokoll der App und das MCP-Protokoll des Clients. |
| Keine Werkzeuge nach einer Änderung der Konfiguration | Prüfen Sie die JSON-/TOML-Syntax, starten Sie den Client neu oder verbinden Sie ihn erneut und prüfen Sie dessen Serverstatus und Berechtigungen. |
| Ein Werkzeug lehnt einen Dateipfad ab | Lesen Sie den genannten Grund. Verwenden Sie einen absoluten Pfad auf dem Computer, auf dem der Server läuft. Prüfen Sie den Zugriff und die Einschränkungen des Werkzeugs. Im Live-Betrieb verweigern `open_project` und `new_document` das Ersetzen des geöffneten Dokuments; verwenden Sie File > Open oder File > New in der App. Schwächen Sie keine Ablehnung ab, damit ein Test bestanden wird. |

## Was ein Agent tun kann

Der übliche Ablauf ist `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Die Antwort des Servers auf die erste Nachricht des Clients sagt dasselbe, und `get_job` gibt jederzeit das gesamte Dokument zurück. Die aktuelle, maßgebliche Werkzeugliste ist das, was der Aufruf `tools/list` des Clients zurückgibt; die Gruppen unten sind die Werkzeuge im aktuellen `main`.

| Bereich | Werkzeuge |
|---|---|
| Dokument und Verlauf | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Hilfe | `list_tips` |
| Modelle, Modellgruppen und gemeinsame Geometrien | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF- und SVG-Profile | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Gravurtext | `insert_text` |
| Schnelle Arbeitsgänge (Formen nach Bemaßungen) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Text aus Kontur-Schriftarten (geschlossene Formen) | `insert_outline_text` |
| Aufspannungen und Werkstücknullpunkte | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Spannvorrichtungen und Spannmittel | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Werkzeuge und Werkzeughalter | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Werkstoffe und Schnittdaten | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Aufspannplan | `export_setup_sheet_pdf` |
| Sim-Auftrag | `export_sim_job` |
| Werkzeugkörper und -nummern | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Werkzeugkomponenten und -baugruppen | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Arbeitsgänge | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Musterordner | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Lochmuster aus Zahlenwerten (ohne Modell) | `add_hole_pattern` |
| Verschachteln auf Blech (zustandsloses Layout) | `nest_sheet` |
| Eine ausgewählte Bohrung in eine Bohrungsliste aufnehmen oder daraus entfernen | `add_picked_hole`, `remove_picked_hole` |
| Die Einstellung Tilted plane (3+2) (geschwenkte Ebene) eines planaren Arbeitsgangs aus einer ausgewählten ebenen Fläche | `set_tilt_from_face` |
| Geometrie auswählen | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generieren, Prüfen, Postprozessor | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Agie-Sollmaßprüfung | `create_agie_inspection`, `export_agie_inspection` |
| Import von Messtaster-Messungen | `import_probe_results` |

Die Werkzeuge für Dokument-Registerkarten funktionieren nur in einem verbundenen Live-Fenster. `list_documents` gibt stabile IDs zurück und kennzeichnet die aktive Registerkarte. `activate_document` und `close_document` verweigern die Ausführung, während ein Postprozessor läuft oder angehalten wird. Andere MCP-Werkzeuge wirken auf die aktive Registerkarte; Registerkartenwechsel in der GUI werden dem Agenten nicht mitgeteilt. Zurückgestellte Arbeit wartet, bis ihre Registerkarte wieder aktiv ist.

Eine gemeinsame Geometrie ist eine benannte Auswahlliste, die Arbeitsgänge gemeinsam nutzen können sollen; Arbeitsgänge können noch nicht mit einer verknüpft werden. `create_shared_geometry` nimmt `picks` (IDs aus `list_features` auf Teilmodellen oder DXF-Profilen; exakte Wiederholungen werden verworfen) und eine optionale Bezeichnung entgegen und gibt der Geometrie einen stabilen Schlüssel `GeometryN`. Die Werkzeuge zum Umbenennen und Löschen nehmen den Schlüssel oder die Bezeichnung entgegen. Beim Umbenennen bleiben der Schlüssel und die Auswahlen erhalten; beim Löschen wird kein Modell verändert, und Rückgängig stellt die Auswahlen wieder her. Jede Änderung ist ein Rückgängig-Schritt, und eine ungültige Auswahl, eine leere oder bereits vergebene Bezeichnung oder ein unbekannter Name wird ohne jede Änderung abgelehnt, wobei die Meldung das Betreffende beim Namen nennt. `list_shared_geometries` liest nur. Die gemeinsamen Geometrien werden in der Projektdatei gespeichert; ein Projekt, das eine solche enthält, kann von einem älteren Build nicht geöffnet werden.

`list_tips` gibt die Hilfe-Tipps als Daten zurück. Es liest nur und ändert weder das Dokument noch den Rückgängig-Verlauf. Dieselben vier Tipps stehen im Fenster unter **Help > Tips**, und die Startseite kann einen Tipp unterhalb der normalen Aktionen anzeigen. Der Tipp auf der Startseite ist ausgeblendet, während eine Generierung, ein Import, KI-Arbeit oder eine Vorberechnung des Rohteils läuft. **Don't show again** wird in den benutzerspezifischen Einstellungen gespeichert, und **Help > Tips** bleibt verfügbar und kann den Tipp auf der Startseite wiederherstellen. **Show me** öffnet die Seite der Anleitung zu einem Tipp.

`finish_setup_guide` erstellt mit einem Aufruf eine neue Aufspannung. Das optionale `builtin` oder `path` gibt der Aufspannung eine eigene Maschine, und das optionale `post` (der Name eines eingebauten Postprozessors aus `list_posts`) gibt ihr einen eigenen Postprozessor; wird `post` weggelassen, gilt der Postprozessor des Dokuments. Ein Aufruf, der einen Postprozessor festlegt, fragt zuerst nach, wie bei jeder Änderung des Postprozessors.

`list_operation_types` gibt die Parameter jeder Art von Arbeitsgang mit ihren Typen und Standardwerten zurück; `list_tool_catalog` und `list_holder_library` geben die eingebauten Werkzeuge und Werkzeughalter zurück, die ein Agent hinzufügen kann. `list_tool_catalog` nimmt einen Filter entgegen: `kind` (zum Beispiel `"drill"`), einen Bereich `min_diameter` / `max_diameter` in mm, `query` (Text im Namen) und `compact: true` für kurze Zeilen. Der gesamte Katalog ist zu lang für die Antwortbegrenzung des KI-Chat-Bereichs.

`import_model` antwortet beim ersten Import und bei einer Aktualisierung mit `source`, dem `path` und dem `sha256` der Datei, mit der das Modell verknüpft ist. Es akzeptiert SolidCraft-Dateien vom Typ `.sc` und `.solidcraft`. Eine Aktualisierung liefert außerdem `changes`, macht die Arbeitsgänge des Modells veraltet und führt weder ein Generieren noch einen Postprozessor-Lauf aus. `set_model_link` gehört zum Kern-Werkzeugsatz, den der Bereich AI Chat an ein lokales Modell sendet.

`turn_part` dreht die Teile einer Aufspannung so, wie es die Drehzeilen der Seite Setups tun. `deg` besteht aus drei Winkeln um X, Y und Z: Die Teile drehen sich ausgehend von der modellierten Lage **auf** diese Winkel oder, mit `by: true`, ausgehend von ihrer jetzigen Lage **um** diese Winkel. `pivot` hält den Punkt des Teils auf dem Nullpunkt des Werkstückkoordinatensystems (`wcs_origin`, der Standard) oder hält den Mittelpunkt der Begrenzung der Teile an seinem Platz (`part_centre`). `setup` benennt die Aufspannung; ohne diese Angabe wird die aktive Aufspannung verwendet. Ein Aufruf ist ein Rückgängig-Schritt. Er wird abgelehnt, wobei die Meldung das Betreffende beim Namen nennt, bei einer unbekannten Aufspannung, einem `deg`, das nicht aus drei Zahlen besteht, einem anderen Pivot, einer Aufspannung ohne Teil und einer Drehung, die nichts ändert.

`add_operation` und `edit_operation` nehmen `rest.source` mit jedem der beiden Wörter entgegen, die `list_operation_types` auflistet, `entered_tool` oder `previous_operations`. Ein Schlüssel, den die Restmaterial-Gruppe nicht hat, wie etwa `rest.previous_tool`, wird weiterhin abgelehnt, wobei die Meldung ihn beim Namen nennt.

Bei einem Arbeitsgang `Drill` ist `top_z` die R-Ebene der Bearbeitungszyklen zum Bohren (dort, wo die Eilgangbewegung endet und die Vorschubbewegung beginnt, nicht die Bohrungsöffnung). Ein neuer `Drill` setzt `top_z` standardmäßig auf 2 mm über der Modelloberseite (oder bei `add_hole_pattern` auf 2 mm über der Oberseite des Rohteils). Wird `top_z` auf die Oberkante einer Bohrung gesetzt, werden Generieren und Postprozessor trotzdem ausgeführt, mit dem Hinweis `R plane on hole top:`.

Bei einem Arbeitsgang `Contour` nehmen `add_operation` und `edit_operation` optional `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, Standardwerte `0.25`, `1`, `0`) und `finish_feed` (positiv, mm/min) entgegen. Die Angabe `"finish": {}` aktiviert die Abfolge mit ihren Standardwerten, `"finish": null` entfernt sie, `"finish_feed": null` löscht die Vorschub-Überschreibung, sodass die Durchgänge beim Schlichten und die Leerschnitte `feed` übernehmen, und wird einer der beiden Schlüssel weggelassen, bleibt sein aktueller Wert erhalten.

`add_accessory` nimmt `preset` für eine weiche Spannbacke entgegen, eine der neun handelsüblichen Standardgrößen (siehe [Spannmittel](@/guide/set-up/workholding.md)). `add_accessory` und `set_accessory` nehmen `bolt_centres`, `screw` und `material` für eine weiche Spannbacke entgegen; `null` löscht die Schraubenmittelpunkte oder die Schraube. Ein unbekanntes Preset, ein `preset` bei einer anderen Zubehörart und ein unbekannter Werkstoff werden abgelehnt, wobei die Meldung das Betreffende beim Namen nennt.

### Werkzeugreferenz und Prompt für lokale Modelle

`camcraft-cli mcp reference` gibt eine Markdown-Tabelle aller Werkzeuge aus, mit ihren Argumenten und ihrer vollständigen Beschreibung. Der Befehl liest dieselbe Tabelle wie `tools/list`, daher ist sie nie veraltet. `camcraft-cli mcp prompt` gibt einen kompakten Prompt für ein lokales Modell aus (zum Beispiel über Ollama, LM Studio oder `llama-server`): die Arbeitsregeln, dann eine Zeile pro Werkzeug. Die Voreinstellung Local Prompt-JSON des AI-Chat-Panels sendet dieselben Regeln.

### Ausrichtung und Nullpunkte

`align_part_cylinder` übernimmt ein `pick` einer Zylinderwand aus `list_features`. Wählen Sie `target: "x"`, `"y"` oder `"z"` (Standard Z). Das optionale `flip` kehrt die Achse um; `angle_deg` dreht das ausgerichtete Bauteil um diese Achse. Dies ändert die Ausrichtung des Bauteils, nicht das Werkstückkoordinatensystem.

`place_setup_origin` behält die Drehung des Werkstückkoordinatensystems bei. Setzen Sie `source` auf `model_box` oder `stock_box`, mit `point: "corner"` oder `"centre"`. Verwenden Sie `source: "vertex"` mit einem Eckpunkt-`pick`, um den Nullpunkt auf ein Feature zu setzen. Beide Werkzeuge akzeptieren eine benannte Aufspannung `setup`; ohne Angabe wird die aktive Aufspannung verwendet. Jede Änderung ist ein Rückgängig-Schritt.

### Optionen des Postprozessors

`get_post_options {}` liest die Optionen des Dokuments. Geben Sie `setup` an, um die aufgelösten Optionen einer benannten Aufspannung und den Zustand `follows_document` zu lesen. `set_post_options` verwendet dasselbe explizite Ziel: Ohne `setup` wird das Dokument geändert, auch wenn eine andere Aufspannung aktiv ist. Ausgelassene Felder behalten ihre aktuellen Werte.

Zum Beispiel gibt `set_post_options {"setup":"Finish","per_op":true}` der Aufspannung Finish eigene Optionen. Mit `set_post_options {"setup":"Finish","follow":true}` folgt sie wieder dem Dokument. Kombinieren Sie `follow: true` nicht mit Optionsfeldern. Zu den Optionen gehören `skip_stops`, `per_op`, `threading` (`g32` oder `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` und `explain`. Die zulässigen Werte finden Sie in `tools/list`.

`detect_holes` meldet in seinem Feld `skipped` die Bohrungen, die es nicht anlegt: Lesen Sie das Feld, bevor Sie annehmen, dass aus jeder Bohrung ein Arbeitsgang wurde. Ein abgelehntes Aufbohren wird nicht stillschweigend durch einen Arbeitsgang mit Bohrer ersetzt. Mit `model` hat jede Bohrung eine Angabe `floor` zur Bodenfläche: `through`, `confirmed` oder `unresolved` (die Bohrung mündet ins Leere, keine Bodenfläche).

### Externe NC-Simulation

`simulate_gcode` ist über Headless-MCP über lokales stdio verfügbar. Geben Sie eine vertrauenswürdige lokale, reguläre UTF-8-Datei unterhalb des Arbeitsverzeichnisses des Servers an. Die Pfadprüfung ist eine Konvention für vertrauenswürdige Eingaben. Ein Verzeichniseintrag kann sich zwischen der Prüfung und dem Öffnen ändern. Dateien sind auf 16 MiB und ein Parser-Budget von 100,000 (einhunderttausend) Bewegungen begrenzt. Feste Bearbeitungszyklen zählen vor ihrer Ausführung mit ihrer geschätzten Expansion. Übergeben Sie `path` und die tatsächliche `initial_position_mm` als `[X, Y, Z]` im Werkstückbezugssystem der ersten Bewegung. Verwenden Sie `tool_map`, um eine Werkzeugnummer des Programms an ein Werkzeug des Dokuments zu binden, zum Beispiel `{"7":"EM-0400-2FL"}`. Andere T-Nummern verwenden die Werkzeugnummern des Dokuments. Geben Sie `setup` an, um eine benannte Aufspannung zu wählen, oder lassen Sie die Angabe weg, um die aktive Aufspannung zu verwenden. `dialect` ist standardmäßig `rs274`. Die unterstützten ISO-G-Code-Dialekte für das Fräsen finden Sie in `tools/list`. PICOMAX Klartext liegt außerhalb des Funktionsumfangs dieses Werkzeugs.

Die Antwort enthält die Anzahl der Abschnitte und Bewegungen, das abgetastete Rohteil und die Abweichung, wenn die Aufspannung ein Ziel hat. Befunde enthalten Quellzeilennummern, sofern verfügbar. Programmweite Probleme und Hinweise beschreiben Prüfungen, die keine Quellzeile haben oder nicht durchgeführt werden konnten. Spannvorrichtungen werden wie bei `verify` anhand ihrer geschlossenen Netze beurteilt, sodass ein Werkzeug durch den Spalt in einem Maschinenschraubstock hindurchfahren kann. Eine Spannvorrichtung ohne geschlossenes Netz wird anhand ihres Hüllquaders beurteilt. Der Bericht lässt das Dokument und seine generierten Arbeitsgänge unverändert.

### Postprozessor-Skripte

`list_posts {}` listet die integrierten Postprozessoren und die `.cps`-Dateien des Benutzers auf. Jede Zeile gibt die unterstützten Maschinenarten, die Programmeinheiten, die Dateiendung und die deklarierten Optionen an. `select_post {"post":"Haas"}` wählt den Postprozessor des Dokuments in einem Rückgängig-Schritt. Geben Sie einen `.cps`-Pfad für ein eigenes Skript an oder `null` für den Standard.

`preview_post` führt ein Skript aus und gibt den Programmtext zurück, ohne eine Datei zu schreiben. Geben Sie `source` oder `path` an sowie ein `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Lassen Sie `sample` weg, um die Arbeitsgänge des Dokuments und deren eingebundene Maschinen zu verwenden. Geben Sie `machine` nur für ein Beispiel an. Ein Skriptfehler gibt `ok: false` und die Fehlerzeile zurück, gezählt ab eins. `findings` gibt die Warnungen in der Form der Befunde von `verify` an.

Wenn die Programmschranke oder eine Warnung `post` oder `preview_post` ablehnt, behält die Antwort ihren Text und ergänzt strukturierten Inhalt: `reason` (derselbe Text) und `findings`, in der Form der Befunde von `verify`. Ein geschriebenes `post` führt seine eigenen Warnungen in `findings` auf.

`save_post_script {"file":"my-post","source":"..."}` speichert unter `CAMCRAFT_POSTS` oder unter `camcraft/posts` im Benutzerdatenordner. Geben Sie einen reinen Dateinamen an. Verwenden Sie `"overwrite": true`, um eine vorhandene Datei zu ersetzen. Die laufende App fragt nach, bevor sie einen Postprozessor speichert oder auswählt. Starten Sie den Headless-Server (`camcraft-cli mcp`) mit `--allow-post-save`, um das Speichern zu aktivieren.

`get_readback {}` führt den im Dokument eingebundenen Postprozessor aus, ohne eine Datei zu schreiben. Damit kann ein Programm aus dem integrierten Postprozessor Heidenhain Klartext in einem unterstützten Bezugssystem geprüft werden. Der beratende Bericht gibt `verdict`, `blocks_post`, `findings` und die Anzahl der ausgelassenen Befunde (`more`) an. Jeder Befund gibt eine Regel, den Schweregrad, die Programmzeile oder `null` und eine Meldung an. Bei nicht unterstützter Ausgabe lautet das Urteil `not-checked`, und der Bericht nennt den Grund. Wenn der Postprozessor das Programm ablehnt, gibt das Werkzeug diese Ablehnung zurück. Die Antwort von `post` enthält einen `readback`-Bericht für das geschriebene Programm, auch wenn eine Überschreibung des Postprozessors verwendet wird.

<a id="agie-nominal-inspection"></a>

### Agie-Sollmaßprüfung

Binden Sie die Vorlage Classic 2S in die aktive Aufspannung ein. Platzieren Sie eine DXF auf der Oberseite eines Referenzquaders von 10 mm und setzen Sie den Z-Nullpunkt des Werkstücks auf dessen Oberseite. Verwenden Sie `list_features`, um die geschlossene Kette zu ermitteln. Übergeben Sie deren ID, den Zeichnungsnamen, den Namen des Arbeitsgangs, das Drahtwerkzeug mit 0.25 mm und den Mittelpunkt der Bohrung mit 3 mm an `create_agie_inspection`. Die Startkoordinaten sind Welt-XY in Millimetern. Der Arbeitsgang hat keine Bearbeitungsbedingung und kann gespeichert und wieder geöffnet werden.

Rufen Sie `export_agie_inspection` mit dem Namen des gespeicherten Arbeitsgangs und einem neuen Verzeichnis auf. Der letzte Teil des Verzeichnisnamens liefert den DOS-Dateinamensstamm in Großbuchstaben. Die CLI-Entsprechung ist `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Das Formular zum Anlegen in der Desktop-App befindet sich unter **Setup → Post → Agie nominal inspection**. Wählen Sie den gespeicherten Arbeitsgang aus, um **Export Agie inspection setup** zu verwenden.

Importieren Sie die ISO-Geometrie und belassen Sie beim Skriptimport die zugehörige SBR neben der SBL. Legen Sie ein neues Werkstück an und bestätigen Sie, dass es null Arbeitsschritte hat. Das native Werkstück hat die Länge und die Breite null, weil die XY-Abmessungen des physischen Rohteils unbekannt sind. Die Kontur verwendet den Werkstückbezugspunkt des Projekts. Das Z-Maß des physischen Rohteils und Verfahrwege ohne angegebene Maschinengrenzen bleiben ungeprüft. Der Auftrag wählt den senkrechten Anfahrweg, den die Steuerung als Standard vorgibt. Die Aufspannung des Werkstücks, die tatsächlichen Ein- und Austrittswege des Drahts sowie die wirksamen Erodiereinstellungen bleiben ungeprüft.

Auf der Offline-Classic 2S meldet die formale Prüfung des Auftrags eine nicht definierte Technologie (`Technologie: te definiëren`). Die Prüfung des gesamten Werkstücks meldet außerdem, dass seine Abmessungen zu klein sind (`Dimensions X, Y, Z: Waarde te laag`), weil das Prüfwerkstück für seine unbekannte Länge und Breite null einträgt.

### Sim-Auftrag

`export_sim_job` schreibt den Sim-Job einer Aufspannung in ein neues oder leeres `directory`; `setup` ist erforderlich, wenn das Projekt mehr als eine hat. Es ist derselbe Export wie [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), wo die Dateien und die Ablehnungen aufgeführt sind. Er ändert kein Dokument.

### Werkzeugbibliotheken und Werkzeugtabellen der Maschine

`import_tool_library` und `export_tool_library` akzeptieren native `.camtools`-Dateien sowie `.csv`-Werkzeugtabellen von Tormach PathPilot und `.TCM`-Bibliotheken von Hurco WinMax. Übergeben Sie optional `format` (`"auto"`, `"camtools"`, `"pathpilot"` oder `"hurco"`) und `units` (`"mm"` oder `"inch"`, bei Tabellen der Steuerung standardmäßig die Einheiten des Dokuments). Ein Hurco-`.TCM`-Export lehnt ein Werkzeug ab, dessen Werkzeughalter keine Werkzeuglänge angibt (ein gezeichnetes Profil, ein importierter Körper, ein Komponentenstapel): Exportieren Sie ein solches Werkzeug nach `.camtools`. Zur Feldzuordnung und zu den Ablehnungen siehe [Werkzeuge und Werkzeugbibliotheken](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Werkzeugkomponenten und -baugruppen

Ein Werkzeug mit Wendeschneidplatten kann aus Komponenten aufgebaut werden: einem Werkzeughalter oder Adapter, einem Fräser-Grundkörper mit Plattensitzen und einer Wendeschneidplatte. `list_tool_components` listet die integrierten Komponenten, Ihre Komponentenbibliothek und die Komponenten des Dokuments auf. Mit `compatible_with` werden nur die Komponenten beibehalten, die zu einer gegebenen passen, zum Beispiel die Fräser-Grundkörper, die eine Wendeschneidplatte aufnehmen. `set_tool_assembly` stapelt Komponenten des Dokuments auf einem Werkzeug, und der Durchmesser, der Eckenradius und der Körper des Werkzeughalters ergeben sich aus dem Stapel. `get_tool_assembly` liest den Stapel zurück. `upsert_tool_component` bearbeitet eine gemeinsam genutzte Komponente, und jedes daraus aufgebaute Werkzeug ändert sich im selben Rückgängig-Schritt. `set_tool_component_mesh` gibt einer Komponente ihren Körper aus einer STEP-, STL- oder OBJ-Datei, platziert über ihr Montagekoordinatensystem, wie ein Arbeitsspindelkörper oder ein Drehmaschinenkörper. `edit_user_holder` bearbeitet wie das Werkzeughalterformular einen Werkzeughalter über seine Form (Kegel, Spannsystem, Bohrung, Auskraglänge des Halters ab der Bezugsebene, Nase und größter Durchmesser) in einem Rückgängig-Schritt. `sync_tool_component` übernimmt die Bibliothekskopie einer Komponente in das Dokument. `save_library_component` und `delete_library_component` ändern die Datei Ihrer Komponentenbibliothek. Dies sind Dateiänderungen, die nicht rückgängig gemacht werden können. Integrierte Komponenten sind schreibgeschützt.

### Generierung im Hintergrund und Abbruch

Im Modus **Headless** (`camcraft-cli mcp`) läuft `generate` in einem Worker-Thread im Hintergrund (bei `generate {}` ohne Namensangabe jeweils ein Arbeitsgang in der Reihenfolge des Programms, wobei Arbeitsgänge übersprungen werden, die bereits aktuell sind oder vor ihrer Ausführung entfernt wurden). Der Modus mit Verbindung zur App (`--connect`) bleibt synchron.

Ein abgelehnter Arbeitsgang hält ein `generate` ohne Namensangabe nicht an: Jeder spätere Arbeitsgang wird trotzdem generiert, und jede Generierung ist wie in der App ein echter Schritt, der rückgängig gemacht werden kann. Der Aufruf antwortet dann mit einem Fehler, der jeden abgelehnten Arbeitsgang nennt, je eine Zeile in der Reihenfolge des Programms, und mit einer letzten Zeile `generated: A, B` mit den Arbeitsgängen, die er generiert hat. Ein `generate` mit Namensangabe generiert die genannten Arbeitsgänge neu, unabhängig von ihrem Zustand. `cam.generate()` in einem Skript funktioniert genauso. Um jeden Arbeitsgang neu aufzubauen, ob aktuell oder nicht, siehe [Alle neu generieren](@/guide/automate/mcp-regenerate-all.md).

Während ein Headless-Worker für `generate` läuft:

- Andere Aufrufe antworten sofort im Session-Thread, sodass JSON-RPC-Antworten in einer anderen Reihenfolge als die Anfragen eintreffen können (Zuordnung über `id`).
- `get_job` liest sofort das aktive Dokument und meldet den aktuellen Status des Arbeitsgangs (`"never"` oder `"stale"`), bis der Worker fertig ist und die Werkzeugbahn ablegt (`"ok"`).
- `save_project` antwortet sofort und schreibt das Dokument im aktuellen Stand ohne die noch nicht abgelegte Werkzeugbahn (die üblichen `overwrite`-Regeln für schreibgeschützte und veraltete Dateien gelten weiterhin).
- Ein zweites `generate` wird abgelehnt, solange ein Worker aktiv ist, auch während ein abgebrochener Worker noch anhält (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` und `new_document` werden abgelehnt, solange ein Worker läuft (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Das Bearbeiten oder Rückgängigmachen des Zielarbeitsgangs während der Laufzeit seines Workers ist erlaubt. Wenn der Worker fertig ist, prüft CamCraft jedoch, ob der Arbeitsgang und die zwischengespeicherte Werkzeugbahn noch mit dem vorgemerkten Stand übereinstimmen; haben sie sich geändert, wird das Ergebnis verworfen und `generate` antwortet mit einem Fehler (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Das Löschen des Zielarbeitsgangs während der Laufzeit seines Workers (`delete_operation`, ein `undo` seines Hinzufügens oder eine Umbenennung) stoppt die Generierung. Der Aufruf, der ihn entfernt hat, antwortet zuerst. Danach antwortet `generate` sofort mit einem Fehler (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), mit einer Zeile `not generated: A, B` für die Arbeitsgänge in der Warteschlange, die es nicht mehr bearbeitet. Der Worker wird wie unten beschrieben abgebrochen und gibt seinen Platz frei, wenn er seinen nächsten Abbruchpunkt erreicht.
- Das Senden der JSON-RPC-Benachrichtigung `notifications/cancelled` mit `{ "requestId": <id> }` bricht ein passendes Headless-`generate` ab: Die noch in der Warteschlange stehenden Arbeitsgänge werden entfernt, für die Benachrichtigung und die abgebrochene Anfrage-ID wird keine Antwort gesendet, und ein noch ausstehendes Ergebnis wird verworfen, ohne das Dokument oder den Rückgängig-Verlauf zu verändern. Unterstützte Generatoren prüfen kooperativ auf einen Abbruch, um vorzeitig anzuhalten und den Worker-Platz freizugeben: die Stufenfolge der 3D-Tasche und die Waterline-Ringe auf jeder Z-Ebene, die Raster-Familie (Parallel, Scallop, Blend und Swarf) bei ihrer nächsten Zeile, das Morph-Lofting bei seiner nächsten Ebene, die Pencil- und Corner-Durchgänge bei ihrer nächsten Kante oder ihrem nächsten Lauf, die Schaft- und Werkzeughalterprüfung des Verifizierers auf jeder Schnitthöhe sowie die Grenzpunkte eines Generierungsauftrags beim Start und nach der Restberechnung. Ein abgebrochener Generator liefert keine Werkzeugbahn. Andere Durchgänge beenden ihren aktuellen Schritt, bevor sie den Platz freigeben, sodass ein zweites `generate` eine Zeit lang abgelehnt werden kann. Bei EOF auf der Standardeingabe wartet der Server, bis ein nicht abgebrochener aktiver Worker fertig ist und seine Antwort geschrieben hat, bevor er sich beendet.

### Verschachteln auf Blechen

`nest_sheet` legt 2D-Teile auf rechteckige Bleche und antwortet mit dem Layout als zustandslosem Vorschlag: die Platzierungen je Blech, die Stückzahlen und die Ausnutzung sowie die nicht platzierten Teile mit der Begründung des Solvers. Jede Platzierung gibt `tx`, `ty`, `angle_deg` und `mirrored` an. Wenden Sie diese in folgender Reihenfolge an: die X-Koordinate spiegeln (`x` zu `-x`), wenn `mirrored` gesetzt ist, dann um den Ursprung der Teilekoordinaten um `angle_deg` gegen den Uhrzeigersinn drehen, dann um `tx` und `ty` verschieben. Bei einem gespiegelten Teil mit 90 oder 270 Grad ergibt eine andere Reihenfolge eine andere Position.

## Beispielsitzung

Jeder Aufruf ist ein `tools/call`; die Antworten unten sind gekürzt.

1. `import_model { "path": "bracket.step" }` - das Modell wird dem Dokument hinzugefügt.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - Rohteil für die aktive Aufspannung. Ein Quader oder Zylinder behält die Lage des Quader- oder Zylinder-Rohteils der Aufspannung bei (zum Beispiel nach `fit_stock`); geben Sie `origin` ([x, y, z], mm) an, um es zu platzieren. Eine Aufspannung, die noch kein Rohteil hat oder ein Rohteil aus einem Modell verwendet, beginnt am Ursprung. Ein Rohteil aus einem Modell sitzt auf seinem Modell und lehnt `origin` ab.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - das Werkzeug wird in das Dokument aufgenommen.
4. `list_operation_types {}`, dann `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - ein Arbeitsgang, der mit den Standardwerten der Art vorbelegt ist. Er ist noch nicht generiert.
5. `generate {}` - Werkzeugbahnen für jeden Arbeitsgang, der nicht aktuell ist.
6. `verify {}` - Befunde je Arbeitsgang und die Freigabeprüfung für den Postprozessor auf Programmebene; `"ok"` ist nur dann wahr, wenn eine Ausgabe des Postprozessors geschrieben würde.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - die Namen der geschriebenen Dateien oder die Gründe der Ablehnung.
8. `undo {}` - nimmt die letzte Änderung zurück, wenn das Ergebnis nicht Ihren Wünschen entspricht.

## Das Panel AI Chat

Das Fenster hat einen andockbaren Bereich, in dem Sie mit einem KI-Modell sprechen können, ohne die App zu verlassen. Öffnen Sie ihn über **View > Panels > AI Chat**; er öffnet sich neben Properties. Er ruft dieselben MCP-Werkzeuge auf wie ein externer Agent, sodass jede Änderung ein rückgängig zu machender Befehl mit denselben Prüfungen ist.

Was der Bereich bietet:

- **Provider** und **Model**. Die Anbieter sind Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON und Local Q&A (Read-Only). **Choose model** listet die Modelle des Anbieters auf. Die Zeilen darunter geben an, wo der Anbieter läuft und was das Modell kann.
- **Offline only** lehnt jede Cloud-Voreinstellung ab, bevor etwas gesendet wird.
- **Attach selection** sendet Ihre aktuelle Auswahl mit dem Prompt. Die Option ist aus, bis Sie sie anhaken. **Attach screenshot** ist deaktiviert: Der Bereich meldet, dass die Erfassung eines Screenshots des Viewports nicht verfügbar ist.
- Ein Feld **Prompt** mit **Send** und **Cancel**. Jedes Werkzeug, das das Modell aufruft, erscheint als Karte mit seinem Status.
- Ein Modell mit Werkzeugen führt die meisten davon direkt aus, fragt aber vorher nach bei einem Werkzeug, das den Postprozessor ausführt, etwas löscht (jedes `delete_`-Werkzeug), das Dokument ersetzt, eine Datei liest oder schreibt (jeder Aufruf mit `path` oder `output`) oder die Maschine, den Postprozessor, den Dreh-Schwenktisch, den Blechauftrag, den Modus Teil-in-Spindel oder die Belastbarkeitsangabe der Spannmittel ändert. Beispiele: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** und **load_machine**. Ein lokales Modell ohne Werkzeuge und **Local Prompt-JSON** fragen vor jedem Werkzeug nach, das das Dokument ändert. **Local Q&A (Read-Only)** führt keine Werkzeuge aus und zeigt ein Banner an. Eine Rückfrage zeigt **Confirmation required**, das Werkzeug und seine Argumente an, mit **Allow** und **Deny**. Deny teilt dem Modell mit, dass der Benutzer abgelehnt hat.
- **Undo Turn** macht alle Änderungen einer Chat-Runde mit einem Klick rückgängig. Die Funktion ist deaktiviert und verweigert die Ausführung, sobald Sie danach von Hand eine Änderung vorgenommen haben.

Der native Desktop-Bereich verbindet sich mit den Cloud-Anbietern und mit lokalem Ollama. Schlüssel kommen zuerst aus Umgebungsvariablen, andernfalls aus dem Schlüsselbund des Betriebssystems über **Set API key...** im Panel. Alle lokalen Voreinstellungen des Panels verwenden Ollama, und das Panel hat kein Feld für den Endpunkt. Unter [KI mit CamCraft verwenden](@/guide/automate/ai.md) finden Sie die Einrichtung der Anbieter, externe Clients, aktuelle Grenzen und vier ausgearbeitete CAM-Aufgaben.

## Rückgängig und Wiederholen

Jedes Werkzeug, das etwas ändert, ist ein Rückgängig-Schritt, und `undo` / `redo` durchlaufen denselben Verlauf wie Ctrl+Z / Ctrl+Y. Im verbundenen Modus ist das der Verlauf des geöffneten Fensters, sodass Sie den Schritt eines Agenten von Hand rückgängig machen können und der Agent Ihre Schritte rückgängig machen kann.

## Ablehnungen

Ein Werkzeug, das nicht tun kann, worum es gebeten wurde, antwortet mit einem Fehler, der das Werkzeug und den Grund nennt, zum Beispiel `edit_operation: ...`, und das Dokument bleibt unverändert. Ein Argument, das das Werkzeug nicht kennt, wird abgelehnt und nicht ignoriert, sodass ein Tippfehler nie als „erledigt“ erscheint. Es gelten dieselben Gründe, die auch das Fenster nennt: siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md). Ein unerwarteter interner Fehler wird abgefangen und als Ablehnung gemeldet; er beendet die Sitzung nicht.

`save_project` über die zuletzt geöffnete oder gespeicherte Datei wird abgelehnt, wenn sich diese Datei auf dem Datenträger geändert hat, nachdem die Sitzung sie geöffnet oder gespeichert hat. Zum Beispiel hat ein zweites CamCraft-Fenster, ein `git pull` oder ein Kollege in einem freigegebenen Ordner sie geschrieben. Der Fehler nennt die Datei. Speichern Sie unter einem anderen Pfad oder rufen Sie das Werkzeug erneut mit `overwrite: true` auf, um die Datei zu ersetzen. Im Fenster zeigt Save im selben Fall eine Rückfrage an.

Manche Änderungen gelingen mit einem Feld `warning` auf oberster Ebene statt mit einer Ablehnung. Bei der Tasche **2D Pocket** enthalten `add_operation`, `edit_operation`, `set_tool` und `set_operation_area` das Feld `"warning"`, wenn das Werkzeug keine Position innerhalb genau des Bereichs hat, den `generate` schneiden wird (nach Abzug von Werkzeugradius und `stock_to_leave`), und warnen, dass `generate` ihn als schmaler als das Werkzeug ablehnen wird. Dagegen wird bei **Slot** ein `edit_operation`, das `width`, `stock_to_leave` oder `floor_radius` so ändert, dass das Werkzeug breiter als `width - 2 * stock_to_leave` ist, rundweg abgelehnt und lässt das Dokument unverändert.

## Sicherheit

Für einen Agenten gelten dieselben Regeln wie für Sie. `verify` meldet, was den Postprozessor blockieren würde, und `post` lehnt mit Angabe der Gründe ab, wenn ein Arbeitsgang veraltet ist, die eigenen Prüfungen eines Arbeitsgangs etwas Unsicheres gefunden haben, die Simulation eine Konturverletzung findet oder eine Maschinengrenze überschritten wird. Ein Agent hat keine Möglichkeit, diese Prüfungen zu überspringen. Ein ausgegebenes Programm wird trotzdem auf die übliche Weise erprobt: Sehen Sie es im G-Code-Viewer durch und erproben Sie es an der Maschine (Luftschnitt, Einzelsatz, Vorschub-Override reduziert), bevor Sie Material zerspanen. Siehe [Ausgabe mit dem Postprozessor](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Erste Prüfung

Prüfen Sie zuerst im Client den Status des CamCraft-Servers und die Werkzeugliste. Das Auflisten der Werkzeuge (`tools/list`) erfordert weder eine Modellanfrage noch einen kostenpflichtigen Anbieteraufruf. Wenn Sie einen Agenten-Prompt verwenden, kann dessen Anbieter diese Unterhaltung berechnen:

> Verwenden Sie nur den CamCraft-Server. Listen Sie seine Werkzeuge auf und rufen Sie dann `list_operation_types` mit `{}` auf. Melden Sie die verfügbaren Arbeitsgangarten. Importieren, ändern, erzeugen oder speichern Sie nichts und geben Sie nichts über den Postprozessor aus.

Erfolg bedeutet eine nicht leere Werkzeugliste und ein Ergebnis mit Arbeitsgangarten, Parametern und Standardwerten, nicht nur die Aussage des Modells, es sei verbunden. Rufen Sie im verbundenen Modus außerdem `get_job` auf und vergleichen Sie dessen Aufspannung mit dem geöffneten Fenster. Dies ist nur lesend. Im Headless-Modus ist ein leerer, unabhängiger Auftrag normal. Keine der beiden Prüfungen beweist, dass ein Bearbeitungsprogramm sicher ist. Wenn die Prüfung fehlschlägt, lesen Sie [Verbindungsdiagnose](#connection-diagnostics), bevor Sie um irgendeine Änderung bitten.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
