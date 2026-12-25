> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# SolidCraft und CamCraft mit einem externen Agenten steuern

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Ein externer MCP-Client wie Claude Code kann in einer Unterhaltung mit beiden Desktop-Apps verbunden sein. SolidCraft erstellt das Bauteil. CamCraft importiert die gespeicherte Geometrie und erstellt das Programm für ihre Schnitte. Das ist nicht der in CamCraft eingebaute AI Chat, der als SolidCraft-Client agiert.

Diese Anleitung verwendet lokale Dateien und zwei sichtbare Desktop-Fenster. Sie endet bei der Softwareprüfung. Sie lässt keine Maschine laufen und stellt keine Maschinensicherheit her. Die Befehlsbeispiele wurden gegen Quelltext und Hilfe geprüft, nicht als vollständige Sitzung mit zwei Apps ausgeführt. Verwenden Sie die Tool-Schemas Ihrer installierten Versionen.

## Beide Fenster verbinden

Installieren Sie zuerst beide Desktop-Apps und ihre passenden CLIs. Nehmen Sie die CLIs in `PATH` auf, oder verwenden Sie unten ihre vollständigen Pfade zu den ausführbaren Dateien. Legen Sie einen eigenen lokalen Ordner für dieses Beispiel an. Der Ordner muss existieren, bevor SolidCraft startet. Ersetzen Sie `/home/USER/cad-cam-demo` unten überall durch seinen absoluten Pfad. Geben Sie einem Agenten keinen Zugriff auf Ihren gesamten Home-Ordner.

Starten Sie die Apps in getrennten Terminals:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Das sind zwei verschiedene Loopback-Ports, keine HTTP-URLs. Halten Sie sie lokal; leiten Sie sie nicht an einen anderen Computer weiter und machen Sie sie nicht öffentlich zugänglich. SolidCraft liest das Steuer-Token aus der Datei, die seine App für diesen Port schreibt. Kopieren Sie das Token nicht in einen Chat oder eine Client-Konfiguration. Siehe die öffentliche [MCP-Dokumentation](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) für Sandbox-Pakete und das Auffinden der Token-Datei.

Fügen Sie für Claude Code diese Einträge in die `.mcp.json` des Projekts ein. Behalten Sie vorhandene Einträge bei. Ersetzen Sie bei Bedarf die Namen der ausführbaren Dateien durch vollständige Pfade. Maskieren Sie unter Windows Backslashes in JSON-Pfaden als `\\`.

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

Starten Sie den Client neu und genehmigen Sie die zwei Servereinträge. Jeder dem Client zugewandte Server spricht MCP über stdio. Jede CLI stellt die Verbindung zu ihrem eigenen App-Fenster her. Verwenden Sie für einen anderen MCP-Client dessen Konfigurationsformat für stdio-Server mit denselben Befehlen und Argument-Arrays; `.mcp.json` ist spezifisch für Claude Code. Registrieren Sie diese Ports nicht als Streamable-HTTP-Endpunkte.

Bestätigen Sie beide Verbindungen mit der Tool-Liste des Clients. Fragen Sie bei SolidCraft `version {}` und `inspect_design {}` ab. Fragen Sie bei CamCraft `get_job {}` ab. Bestätigen Sie, dass die Antworten die vorgesehenen Fenster beschreiben, bevor Sie Änderungen vornehmen. Der Client kann den Tool-Namen einen Servernamen voranstellen. In dieser Anleitung bezeichnen **SolidCraft** und **CamCraft** den Server; die Namen im Code sind die Tools, die jeder Server veröffentlicht, vor clientspezifischen Präfixen.

Ohne `--connect` legt CamCraft ein separates Headless-Dokument an. Sein Fenster zeigt diese Änderungen nicht. Sein Headless-Server zeichnet Modellverknüpfungen auf, führt aber den Dateiwächter des Fensters nicht aus.

## Beispiel: eine Platte mit einer Durchgangsbohrung

Verwenden Sie leere Beispieldokumente, keinen vorhandenen Auftrag. Speichern Sie vorhandene Arbeit, bevor Sie beginnen. Sagen Sie dem Agenten:

> Erstellen Sie mit SolidCraft eine Platte in Millimetern, 40 mal 30 mal 10, mit einer Durchgangsbohrung von 6 mm bei X20 Y15. Speichern Sie sie lokal. Importieren Sie sie in CamCraft und bereiten Sie einen Bohr-Arbeitsgang an einem Rohling mit passender Größe vor. Erzeugen und prüfen Sie, geben Sie aber nichts mit dem Postprozessor aus. Fragen Sie vor Änderungen an der Maschine oder am Postprozessor nach. Halten Sie bei jedem Fehler oder jeder unerwarteten Bemaßung an. Senden Sie ohne meine ausdrückliche Erlaubnis keine Screenshots oder CAD-Daten an einen Cloud-Anbieter.

### 1. Das Bauteil in SolidCraft erstellen und speichern

Prüfen Sie, dass die Dokumenteinheiten von SolidCraft Millimeter sind. Prüfen Sie mit seinem Tool `describe_command` mit `{"id":"solid.box"}` und `{"id":"solid.hole"}` die installierten Befehlsverträge. Die öffentliche [Modellierungsreferenz](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) dokumentiert diese Befehlsformen. Senden Sie jede Zeile in dieser Reihenfolge an **SolidCraft**:

| Tool | Argumente |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Der Quader beginnt an seiner unteren Ecke, nicht in seiner Mitte. Ein Loch ohne `depth` geht durch alles. Prüfen Sie auf einen einzigen endgültigen Körper, Grenzen von [0,0,0] bis [40,30,10] und das Loch durch die obere Fläche. Prüfen Sie Feature-Fehler vor dem Speichern. Lassen Sie beim Speichern von `.sc` den nativen Modell-Cache aktiviert. Behandeln Sie die Erfolgsmeldung eines Tools nicht als Beweis für die Form.

CamCraft liest `.sc`- und `.solidcraft`-Container, aber nur deren zwischengespeicherte endgültige Geometrie. Es spielt die Parameter, Skizzen oder den Feature-Verlauf von SolidCraft nicht erneut ab. Der aktuelle Reader verlangt:

- einen endgültigen B-Rep-Körper, nicht mehrere Körper, keinen Netzkörper und keine Baugruppeninstanz;
- einen Körper aus der Wurzel des Designs, nicht einen Körper in einer Komponente. CamCraft lehnt einen Körper eines verknüpften Designs, einer platzierten Kopie oder einer verschobenen Komponente namentlich ab. Es wendet die Platzierung der Komponente noch nicht an (#6707).
- Dokumenteinheiten `mm`, `cm`, `m`, `in` oder `ft` (das Modell hat in jeder davon seine wahre Größe);
- ein gültiger Cache, dessen Dokument- und Nutzlast-SHA-256-Digests übereinstimmen;
- ein unterstütztes Container-/Cache-Layout und eine `SCBREP05`-Körperkodierung.

Die aktuellen Cache-Layouts sind `solidcraft-model-cache/8` und `solidcraft-model-cache/10` mit dem Producer `solidcraft-truck-adapter/4`. Eine neuere SolidCraft-Datei kann inkompatibel sein, auch wenn ihre Endung `.sc` ist. Lesen Sie eine Ablehnung; umgehen Sie sie nicht und benennen Sie die Endung nicht um.

Wird der native Import abgelehnt, verwenden Sie **SolidCraft** `export` mit `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Verwenden Sie dann diesen STEP-Pfad für den CamCraft-Import und die Verknüpfung unten. Exportieren Sie nur das gewünschte Bauteil, wenn das Design weitere Körper hat; verwenden Sie den Exportfilter `bodies` von SolidCraft mit den tatsächlichen Körpernamen. STEP ist eine Geometrieübergabe, keine parametrische Übertragung und keine Übertragung des Verlaufs zwischen Apps. Eine STEP-Kopie eines Designs mit Komponenten (ein verknüpftes Design, eine platzierte Kopie oder eine verschobene Komponente) ist eine STEP-Datei einer Baugruppe. CamCraft lehnt sie namentlich ab, wenn die Baugruppe ein Bauteil verschiebt, dreht oder wiederholt, weil es Baugruppenplatzierungen noch nicht anwendet (#6707).

### 2. Die Verknüpfung in CamCraft importieren und prüfen

Senden Sie diese Aufrufe an **CamCraft**. Erlauben Sie im Fenster den Lesezugriff auf genau diese Datei, wenn Sie dazu aufgefordert werden:

| Tool | Argumente |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Ein Import aus einer Datei verknüpft das Modell bereits. Prüfen Sie in `get_job` das Feld `models[].source`: Es zeichnet `path` und `sha256` auf. Bestätigen Sie die Bemaßung und die Ausrichtung im Fenster. Ein Name, den ein Modell bereits verwendet, aktualisiert dieses Modell; verwenden Sie daher `Plate` nicht für ein nicht zugehöriges Bauteil erneut.

Um ein vorhandenes Modell ausdrücklich zu verknüpfen, verwenden Sie **CamCraft** `set_model_link` mit `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Das zeichnet den aktuellen Datei-Digest auf; es importiert die Datei **nicht**. Verwenden Sie `import_model`, um abweichende Geometrie zu synchronisieren, bevor Sie eine Verknüpfung setzen. Um die Überwachung zu beenden, verwenden Sie `{"model":"Plate","path":null}` mit demselben Tool. `set_model_link` steht in dem Register, das `tools.rs::all()` zusammenstellt. `LinkWatch` ist ein interner Fensterdienst, kein aufzurufendes MCP-Tool.

### 3. Den Bohr-Arbeitsgang in CamCraft erstellen

Dieses Beispiel beginnt mit einem Rohling, der bereits auf den äußeren Quader der Platte zugeschnitten ist. Es führt kein Planfräsen des Rohteils aus und fräst auch seine Außenseite nicht. Prüfen Sie die Maschinenauswahl des Beispiels zuerst und genehmigen Sie sie manuell. Sie ist eine Software-Vorlage, keine bestätigte Definition Ihrer physischen Maschine.

| Tool | Argumente |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

Bestätigen Sie, dass `DR-0600` im installierten Katalog ein Bohrer mit 6 mm ist. Prüfen Sie vor der Erzeugung seine Reichweite, den Werkzeughalter, die Vorschübe, die Spindeldrehzahl, die Lochkoordinaten, die Tiefen, den Durchbruch, das Rohteil und das Werkstückkoordinatensystem. Das Werkstückkoordinatensystem ist hier die obere Ecke der Platte. `detect_holes` füllt einen vorhandenen Arbeitsgang vom Typ Drill (Bohren), Bore (Aufbohren) oder Thread (Gewinde); sein Argument ist der `name` des Arbeitsgangs, nicht das Modell. Prüfen Sie, dass es genau das gewünschte Loch gefunden hat. Fahren Sie mit einer leeren oder unerwarteten Lochliste nicht fort.

Für ein Bauteil mit Taschen listet stattdessen **CamCraft** `detect_pockets` mit `{"model":"Plate"}` erkannte Taschen und Langlöcher auf, ohne einen Arbeitsgang anzulegen. Rufen Sie es nach der Prüfung mit dem zurückgegebenen Feature `index` als `create`, einem kompatiblen Dokument-Werkzeug `tool` und einem Arbeitsgang `name` auf. Zum Beispiel ist `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` nur gültig, nachdem dieses Werkzeug hinzugefügt und Feature 0 bestätigt wurde. Die Platte mit Durchgangsbohrung erfordert keinen Taschen-Arbeitsgang. Die Erkennung nutzt Geometrie, nicht das Versprechen, dass jedes CAD-Feature einem CAM-Arbeitsgang entspricht.

### 4. In CamCraft erzeugen, prüfen und speichern

| Tool | Argumente |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Lesen Sie jeden Hinweis der Erzeugung und jeden Befund der Prüfung. `verify` meldet `ok`, `held_by`, Befunde der Arbeitsgänge und ein `gate` auf Programmebene. Ein erfolgreicher MCP-Austausch ist keine bestandene Prüfung. Halten Sie bei einer Ablehnung, einer veralteten Werkzeugbahn, einer blockierenden Warnung oder einem fehlgeschlagenen Gate an. Beheben Sie die Ursache und prüfen Sie erneut; entfernen Sie keine Sicherheitsprüfung, um zu bestehen. Genehmigen Sie das Schreiben des Projekts, wenn Sie dazu aufgefordert werden. Halten Sie das gespeicherte `.cc`-Projekt getrennt von der CAD-Datei.

## Die CAD-Datei ändern, ohne das Programm unbemerkt zu ändern

Speichern Sie eine bewusste Geometrieänderung in SolidCraft im selben `.sc`-Pfad. Exportieren Sie für den STEP-Ersatz STEP erneut in denselben verknüpften STEP-Pfad; das alleinige Speichern von `.sc` ändert diese STEP-Datei nicht.

Solange das Projekt von CamCraft im Desktop-Fenster geöffnet ist, prüft `LinkWatch` verknüpfte Dateien etwa einmal pro Sekunde. Es prüft den Digest nach einer Änderung von Größe oder Änderungszeit. Ein neuer SHA-256 reiht einen erneuten Import unter demselben Modellnamen über `UpdateModel` ein. Betroffene Arbeitsgänge erhalten den Status **Stale**; Rohteile, die aus diesem Modell erstellt sind, werden ebenfalls aktualisiert. Nichts wird von selbst neu erzeugt oder mit dem Postprozessor ausgegeben. Eine fehlende oder nicht lesbare Quelle lässt das alte Modell an seinem Platz und meldet das Problem. Warten Sie, bis der Import fertig ist, und prüfen Sie den Zustand von Modell und Arbeitsgängen mit `get_job`, bevor Sie fortfahren.

Prüfen Sie die Feature-Auswahlen erneut und führen Sie nach einer Änderung an einem Loch `detect_holes` erneut aus. Prüfen Sie nach einer Änderung an einer Tasche `detect_pockets` erneut und prüfen Sie die Geometrie und Tiefen des Arbeitsgangs. Erzeugen und prüfen Sie dann ausdrücklich erneut. CamCraft im Headless-Betrieb hat keinen automatischen Wächter: Wiederholen Sie `import_model` mit demselben Modellnamen selbst. Absolute Pfade vermeiden Mehrdeutigkeit; fensterrelative Verknüpfungen werden gegen den Ordner des gespeicherten Projekts aufgelöst.

## Flächenauswahlen folgen den SolidCraft-Namen

Ein SolidCraft-Design im Format `.sc` (Modell-Cache-Format 10) behält den SolidCraft-Namen jeder Fläche neben den Facetten des Modells. Eine Datei im Format 10, deren Namen nicht zu den Facetten passen, wird wie bisher importiert, mit einem Hinweis.

Bei einem erneuten Import des Modells folgt die Flächen- oder Patch-Auswahl eines Arbeitsgangs ihrer Fläche anhand des SolidCraft-Namens. Eine Auswahl folgt nur, wenn die Namen keinen Zweifel lassen: Genau eine neue Fläche derselben Art hat dieselben Namen. Das Folgen ist Teil des Undo-Schritts der Aktualisierung.

Ein Arbeitsgang mit einer nachgeführten Auswahl erhält eine Prüfzeile. Die Prüfzeile hält den Postprozessor an, bis Sie den Arbeitsgang als geprüft markieren. Jede Auswahl, die nicht folgen kann, wird in der Meldung zum erneuten Import und im Schlüssel `picks` des Ergebnisses von `import_model` genannt. Wählen Sie diese Flächen erneut. Die Projektdatei speichert den Quellflächen-Datensatz des Modells unter dem optionalen Schlüssel `source_faces`.

## Undo, Genehmigung und Datenschutzgrenzen

- **Zwei Undo-Stapel:** CamCraft `undo {}` ändert nur den Verlauf von CamCraft. SolidCraft `undo {}` ändert nur den Verlauf von SolidCraft. Eine Unterhaltung ist keine verteilte Transaktion. **Undo Turn** im AI Chat von CamCraft macht SolidCraft-Änderungen eines externen Clients nicht rückgängig. Prüfen Sie beide Apps, bevor Sie rückgängig machen; eine Person kann zwischen den Aufrufen des Agenten Änderungen vorgenommen haben.
- **Dateien sind getrennt:** Das Rückgängigmachen eines Imports macht kein Speichern in SolidCraft rückgängig. Der Fensterwächter wendet denselben Datei-Digest nach einem Undo nicht sofort erneut an; eine andere Dateiänderung kann einen weiteren Import auslösen. Speichern Sie wiederhergestellte CAD-Geometrie ausdrücklich, wenn das der beabsichtigte gemeinsame Zustand ist.
- **Manuelle Bestätigung:** Lassen Sie die Genehmigungseinstellungen des externen Clients eingeschaltet. Verlangen Sie eine ausdrückliche Bestätigung für `post`, `load_machine` und `edit_machine`, mit sichtbaren genauen Argumenten. Das Live-Fenster-Gate von CamCraft genehmigt diese Aufrufe nie automatisch. Auch Datei- und Grenzwertänderungen können eine Abfrage auslösen. Wenn ein genehmigungspflichtiger Aufruf gegen das Live-Fenster läuft, öffnet CamCraft einen `"Approve <tool>?"`-Dialog im CamCraft-Fenster und lehnt den Aufruf ab, bis Sie ihn dort genehmigen; danach muss der Client denselben Aufruf mit denselben Argumenten erneut senden (ist ein anderer CamCraft-Dialog geöffnet, schließen Sie diesen zuerst und versuchen Sie es erneut). Ein Headless-Server stellt diese Genehmigungsoberfläche des Fensters nicht bereit; gehen Sie nicht davon aus, dass er sie bereitstellt. Diese Anleitung enthält keinen Aufruf von `post`. Vor jeder späteren Ausgabe mit dem Postprozessor muss eine Person die Maschine, die CNC-Steuerung, den Postprozessor, die Spannmittel, die Werkzeuge, die Werkzeugkorrekturen und Nullpunktverschiebungen und den Ausgabepfad bestätigen. Softwareprüfung kann keine Maschine zertifizieren.
- **Cloud-Datenschutz:** Eine lokale MCP-Verbindung macht den externen Agenten nicht lokal. Tool-Argumente und -Antworten können CAD-Parameter, Namen, Bemaßungen, Dateipfade und Screenshots an den Modellanbieter senden. Holen Sie die ausdrückliche Erlaubnis für diese Daten ein, bevor Sie ein Cloud-Modell verwenden. Verwenden Sie andernfalls einen wirklich lokalen Offline-Agenten und ein lokales Modell. Prüfen Sie die eigenen Netzwerk-, Protokollierungs- und Aufbewahrungseinstellungen dieses Clients. Halten Sie CAD-Übergabedateien auf der lokalen Platte; fügen Sie ihre Rohbytes nicht in die Unterhaltung ein.
- **Kein geerbtes Datenschutz-Gate:** Das `ai_offline_only` in der App von CamCraft, die Schalter für Auswahl/Screenshot und die Antwortgrenzen der Anbieter steuern einen externen Client nicht. Nehmen Sie nicht an, dass er Bildblöcke entfernt oder eine vorgeschlagene Cloud-Richtlinie je Server durchsetzt. Deaktivieren Sie bildliefernde Tools im externen Client, sofern nicht genehmigt. Prüfen Sie auch rein lesende Aufrufe: Das Lesen eines Designs kann es offenlegen, auch wenn sich keine Datei ändert.

## Quellen und weiterführende Literatur

Geprüfte CamCraft-Verträge bei `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Tool-Register und Schemas](../../crates/app/src/mcp/tools.rs), dessen [Modell-Link-Tool](../../crates/app/src/mcp/model_link_tools.rs) und die [erzeugte Tool-Referenz](../agents/mcp-tools.md).
- [CLI-Bridge](../../crates/app/src/mcp/bridge.rs), [Startoptionen](start-options.md) und [Live-Genehmigungs-Gate](../../crates/app/src/mcp/live.rs).
- [Nativer SolidCraft-Reader](../../crates/kernel/src/solidcraft/mod.rs), [Cache-Einschränkungen](../../crates/kernel/src/solidcraft/cache.rs) und [Verknüpfungswächter des Fensters](../../crates/ui/src/model_link_watch.rs).

Die öffentliche MCP-Dokumentation und die Modellierungsreferenz von SolidCraft sind oben bei `69ac4646de58dc64befd804157e95120a1622803` verlinkt. Lesen Sie sie für Änderungen an installierten Versionen. Das sind Schnittstellenreferenzen, kein Nachweis, dass diese Anleitung auf beiden Anwendungen ausgeführt wurde.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28de%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28de%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
