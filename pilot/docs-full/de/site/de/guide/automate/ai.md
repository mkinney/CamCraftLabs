+++
title = "KI mit CamCraft verwenden"
description = "AI Chat oder einen externen MCP-Agenten einrichten, einen CAM-Auftrag erstellen, Änderungen rückgängig machen und die Postprozessor-Ausgabe bestätigen."
weight = 3
aliases = ["guide/ai/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Verwenden Sie **AI Chat** für ein Modell innerhalb der App oder verbinden Sie einen externen MCP-Agenten mit dem geöffneten Fenster. Beide verwenden die Dokumentbefehle und Sicherheitsprüfungen. Eine Antwort der KI ist ein Vorschlag. Prüfen Sie die Karten ihrer Werkzeugaufrufe, die Geometrie und die Werkzeugbahnen, bevor Sie ein Programm übernehmen.

## Das Panel in der App einrichten

Verwenden Sie die native Desktop-App. Öffnen Sie **View > Panels > AI Chat**. Wählen Sie **Provider**, wählen Sie ein Modell unter **Choose model** aus oder geben Sie seinen Namen in **Model** ein, und schreiben Sie in **Prompt**. Wählen Sie **Send**, um eine Runde zu starten. **Cancel** stoppt die weitere Arbeit; prüfen Sie danach die Karten der abgeschlossenen Werkzeugaufrufe.

### Cloud-Anbieter

Ein API-Schlüssel ist ein Geheimnis, mit dem CamCraft Ihr Konto beim Anbieter nutzen kann. Halten Sie ihn geheim wie ein Passwort. Geben Sie ihn nicht in einen Chat-Prompt oder eine Projektdatei ein. Die Cloud-Nutzung kann Geld kosten, getrennt von einem Chat-Abonnement.

Wählen Sie bei **Provider** einen Cloud-Anbieter und dann **Set API key...**. Fügen Sie den Schlüssel in das Passwortfeld ein und wählen Sie **Save key** (oder **Cancel key entry**, um ohne Speichern zu schließen). CamCraft speichert den Schlüssel im Schlüsselbund des Betriebssystems. Das Feld wird nach dem Speichern, nach dem Abbrechen oder bei einem Anbieterwechsel geleert. CamCraft zeigt den gespeicherten Schlüssel nie an. Um ihn zu ersetzen, verwenden Sie erneut **Set API key...**.

Der Status erscheint, wenn Sie einen Anbieter auswählen. **Ready (key from keychain)** oder **Ready (key from environment; overrides the keychain)** bedeutet, dass CamCraft einen Schlüssel gefunden hat. Das beweist nicht, dass der Schlüssel funktioniert oder dass das Konto Guthaben hat. **No key - Set API key...** bedeutet, dass Sie einen Schlüssel hinzufügen müssen. **Test** bleibt deaktiviert, bis CamCraft einen Schlüssel findet. Wählen Sie **Test**, um den Zugriff mit einer kleinen Anfrage an das ausgewählte Modell zu prüfen. CamCraft entfernt Leerzeichen am Anfang und Ende des Texts in **Model**. Ist **Model** leer, wird das Standardmodell des Anbieters verwendet und dessen ID als Hinweis im Feld angezeigt. Das Ergebnis nennt das getestete Modell. Wenn Sie **Model** nach einem Test ändern, lautet der Status `Model changed. Click Test to test this model.`. Öffnen Sie **API key help** im Panel für Links des Anbieters zu Schlüsseln, Abrechnung und Ausgabenlimits. Ein fehlgeschlagener Test zeigt die Ursache (zum Beispiel einen abgelehnten Schlüssel, ein unbekanntes Modell, die Abrechnung, eine Ratenbegrenzung oder das Netzwerk), das Modell und den Host, was Sie versuchen können, und den Fehlertext des Anbieters. Der Schlüssel wird nie angezeigt. Das App-Protokoll erhält denselben Text, sodass Sie ihn einem Fehlerbericht beifügen können. Der Anbieter kann diese Anfrage in Rechnung stellen. Deaktivieren Sie vor einem Cloud-Test **Offline only** in **Settings > AI**. **Remove** löscht nur den Eintrag im Schlüsselbund. Es widerruft den Schlüssel nicht beim Anbieter und entfernt keine Umgebungsvariable.

#### Einen Anthropic-Schlüssel erhalten

1. Melden Sie sich bei der [Anthropic-Konsole](https://platform.claude.com/settings/keys) an und öffnen Sie dann **Settings > API keys**.
2. Wählen Sie **Create key**. Benennen Sie den Schlüssel, zum Beispiel **CamCraft on my Mac**. So können Sie später nur diesen Schlüssel widerrufen. Wenn die Konsole **Where does your code run?** fragt, wählen Sie **Somewhere else - Use an API key**. Die anderen Auswahlmöglichkeiten liefern keinen Schlüssel.
3. Kopieren Sie den Schlüssel sofort. Er beginnt mit `sk-ant-`, und die Konsole zeigt ihn nur einmal an.
4. Fügen Sie ihn in CamCraft in **Set API key...** ein und speichern Sie ihn.
5. Halten Sie ihn geheim. Löschen Sie ihn auf derselben Seite für API-Schlüssel, um ihn zu widerrufen.
6. Prüfen Sie vor der Nutzung die [Abrechnung](https://platform.claude.com/settings/billing) und die [Ausgabenlimits](https://platform.claude.com/settings/spend-limits). Cloud-Anfragen verbrauchen Guthaben.

Siehe die [Anleitung zu API-Schlüsseln](https://platform.claude.com/docs/en/get-api-key) von Anthropic.

#### Einen OpenAI-Schlüssel erhalten

1. Melden Sie sich auf der [Seite für OpenAI-API-Schlüssel](https://platform.openai.com/api-keys) an.
2. Erstellen Sie einen geheimen Schlüssel. Benennen Sie ihn, zum Beispiel **CamCraft on my Mac**.
3. Kopieren Sie ihn sofort. Sichern Sie den geheimen Schlüssel, wenn die Seite ihn anzeigt.
4. Fügen Sie ihn in CamCraft in **Set API key...** ein und speichern Sie ihn.
5. Halten Sie ihn geheim. Löschen Sie ihn auf derselben Seite für API-Schlüssel, um ihn zu widerrufen.
6. Prüfen Sie vor der Nutzung die [API-Abrechnung](https://platform.openai.com/settings/organization/billing/overview) und die [Limits](https://platform.openai.com/settings/organization/limits). Ein ChatGPT-Abonnement liefert kein API-Guthaben.

#### Einen Gemini-Schlüssel erhalten

Ein Abonnement der Gemini-App enthält keinen API-Schlüssel. Erstellen Sie den Schlüssel in Google AI Studio mit Ihrem Google-Konto.

1. Melden Sie sich bei [Google AI Studio](https://aistudio.google.com/api-keys) an.
2. Erstellen Sie einen API-Schlüssel für Ihr Google-Cloud-Projekt. Geben Sie ihm einen Namen, an dem dieser Computer zu erkennen ist.
3. Kopieren Sie den Schlüssel und halten Sie ihn geheim.
4. Fügen Sie ihn in CamCraft in **Set API key...** ein und speichern Sie ihn.
5. Löschen Sie den Schlüssel auf derselben Seite für API-Schlüssel, um ihn zu widerrufen.
6. Lesen Sie die [Abrechnung der Gemini API](https://ai.google.dev/gemini-api/docs/billing). Prüfen Sie vor der Nutzung die Abrechnung und die Kontingente des Projekts.

#### Schlüssel aus Umgebungsvariablen und Modellauswahl

| Gewählter Anbieter | Zugangsdaten | Standardmodell | Einrichtung |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Wählen Sie diese Voreinstellung, um den Standard zu verwenden, oder wählen Sie in **Model** eine andere Claude-Modell-ID aus oder geben Sie sie ein. |
| OpenAI (ChatGPT-Modelle) | OPENAI_API_KEY | `gpt-6.2-sol` | Verwendet die Responses API. Ein Modell, das nur Chat Completions unterstützt, kann nicht verwendet werden. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Wählen Sie diese Voreinstellung, um den Standard zu verwenden, oder wählen Sie eine andere Google-Gemini-Modell-ID aus oder geben Sie sie ein. |

Deaktivieren Sie **Offline only** in **Settings > AI**, um einen Cloud-Anbieter zu verwenden. Senden Sie eine Anfrage, die nur liest: „Lies den aktuellen Auftrag und sage mir, welche Aufspannung aktiv ist. Ändere nichts.“ Prüfen Sie, ob die zurückgegebene Aufspannung mit dem Browser übereinstimmt.

Die App liest zuerst die nicht leere Umgebungsvariable und dann den Schlüsselbund des Betriebssystems. Ein Schlüssel aus der Umgebung hat Vorrang vor einem gespeicherten Schlüssel, auch vor einem Ersatz, den Sie speichern. Entfernen Sie die Variable aus der Startumgebung der App, um den gespeicherten Schlüssel zu verwenden. Starten Sie die App neu, nachdem Sie ihre Startumgebung geändert haben. Eine über das Dock gestartete App erhält normalerweise keine Variablen aus Ihrer Shell.

Der Dienst im Schlüsselbund heißt **camcraft-ai**. Die Konten sind **anthropic**, **openai** und **gemini**. Die native Speicherung verwendet den macOS-Schlüsselbund, den Windows Credential Manager oder unter Linux den freedesktop Secret Service. Schlägt der Zugriff auf den Schlüsselbund fehl, meldet CamCraft diesen Fehler ausdrücklich beim Namen. Schlüssel werden weder im CAM-Projekt noch in der Einstellungsdatei gespeichert.

#### Berechtigungsabfragen des Schlüsselbunds im Betriebssystem

Beim ersten **Send**, nachdem Sie einen Schlüssel gespeichert haben, kann macOS melden, dass CamCraft vertrauliche Informationen verwenden möchte, die in **camcraft-ai** gespeichert sind. Dabei kann das Passwort des Schlüsselbunds **login** verlangt werden. Das ist normalerweise Ihr Anmeldepasswort für den Mac. Geben Sie es in der Abfrage von macOS ein, niemals in das Schlüsselfeld von CamCraft. Wählen Sie **Always Allow**, um auch spätere Lesezugriffe zu erlauben. **Allow** erlaubt nur einen einzigen Lesezugriff, sodass macOS beim nächsten **Send** erneut fragen kann. Auch eine Bereitschaftsprüfung oder **Test** kann diese Abfrage auslösen.

CamCraft ist nicht codesigniert. Nach einem Update kann macOS erneut fragen, weil sich die Anwendung geändert hat. Das ist zu erwarten.

Windows speichert den Schlüssel im **Credential Manager**. Windows kann nach einer Berechtigung oder einer Authentifizierung des Kontos fragen oder den Zugriff ohne Abfrage zulassen. Linux verwendet den **Secret Service**, etwa einen Schlüsselbund der Desktopumgebung. Der Desktop kann Sie auffordern, den Schlüsselbund zu entsperren oder den Zugriff zu genehmigen. Wenn kein Secret Service verfügbar ist, meldet CamCraft, dass der Speicher nicht verfügbar ist.

### Ollama und der reine Offline-Modus

Installieren Sie Ollama von der [Download-Seite](https://ollama.com/download) und starten Sie es dann. Folgen Sie dem [Schnelleinstieg](https://docs.ollama.com/quickstart), um ein Modell zu installieren. Führen Sie zum Beispiel `ollama pull ornith-1.5:35b` im Terminal aus. Wählen Sie ein Modell, das in den Arbeitsspeicher Ihres Computers passt.

Ollama läuft unter http://localhost:11434. Das Panel verwendet dessen OpenAI-kompatiblen Endpunkt unter http://localhost:11434/v1. CamCraft startet Ollama nicht. Starten Sie zuerst die Ollama-App oder führen Sie `ollama serve` aus. Wenn sich die Ollama-App in Ihrer Menüleiste befindet, läuft der Server bereits. Wenn die App nicht läuft, starten Sie den Server mit `ollama serve`. Prüfen Sie ihn mit `curl http://localhost:11434/api/version` oder `ollama list`. Unter Linux prüft `systemctl status ollama` den installierten Dienst. Der Status nennt einen nicht erreichbaren Server oder ein nicht installiertes Modell, bevor Sie einen Prompt senden. Solange der Server nicht erreichbar ist, prüft CamCraft ihn alle 5 Sekunden erneut. **Test** zeigt **Testing...** und dann das Ergebnis: bestanden oder fehlgeschlagen. Starten Sie Ollama, wenn der Server nicht erreichbar ist. Installieren Sie genau das in **Model** genannte Modell, falls es fehlt, und wählen Sie dann erneut **Test**.

1. Wählen Sie **Offline local (Ollama)** (oder **Local Prompt-JSON** oder **Local Q&A (Read-Only)**).
2. Lassen Sie **Model** leer (`Automatic: installed tool-capable model`), wählen Sie ein installiertes Modell unter **Choose model** aus oder geben Sie dessen exakten Namen in **Model** ein. Wählen Sie **Get Ollama models**, um die Ollama-Bibliothek zu durchsuchen, oder öffnen Sie **Ollama setup** für Links zum Herunterladen und Installieren.
3. Aktivieren Sie **Offline only** unter **Settings > AI**. Der AI Chat enthält einen Link dorthin.
4. Senden Sie die obige Nur-Lese-Anfrage.

Wenn **Model** bei einer lokalen Voreinstellung leer ist, ruft **Send** `GET /api/tags` auf und prüft jedes installierte Modell in der Reihenfolge des Servers mit `POST /api/show`. CamCraft wählt das erste installierte Modell, das Werkzeuge unterstützt, und behält dabei den Bestätigungsmodus der gewählten Voreinstellung bei. Ein ausdrücklich in **Model** eingetragener Name bleibt wie eingegeben und wird nie automatisch ersetzt. Wenn die Fähigkeitsabfrage eines Modells fehlschlägt, prüft CamCraft die übrigen installierten Modelle. Die Erkennung bricht nach 5 s pro Anfrage und nach 20 s insgesamt ab. Wenn die Erkennung alle installierten Modelle prüft, ohne ein Modell mit Werkzeugunterstützung zu finden, meldet CamCraft den Grund und schlägt `ollama pull ornith-1.5:35b` vor. Wenn das Gesamtzeitlimit abläuft, fordert es Sie auf, einen Modellnamen in **Model** einzugeben. Wenn die Anfrage der Modellliste fehlschlägt, fordert es Sie auf, Ollama zu starten und erneut zu senden. Wenn eine Chat-Anfrage nach der automatischen Auswahl fehlschlägt, nennt die Fehlermeldung das gewählte `automatic model`.

Setzen Sie diese Umgebungsvariablen vor `ollama serve`:

| Variable | Wirkung |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Ändert den Port. Der Client würde `http://127.0.0.1:11500/v1` benötigen. Das Panel hat noch kein Feld für den Endpunkt; behalten Sie für CamCraft die Standardadresse bei. |
| `OLLAMA_HOST=0.0.0.0:11434` | Macht den Server für andere Computer erreichbar. Jeder in diesem Netzwerk kann ihn verwenden. Das lokale Panel von CamCraft verbindet sich nur mit Loopback; es kann sich noch nicht mit einem entfernten GPU-Server verbinden. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Gibt der Werkzeugliste mehr Kontextplatz. Verwenden Sie dies, wenn der Computer genug Arbeitsspeicher hat. Ein kleiner Kontext kann die Werkzeuge abschneiden. |
| `OLLAMA_KEEP_ALIVE=30m` | Hält das Modell zwischen den Nachrichten geladen. Dies vermeidet ein erneutes Laden bei jedem Send. |

Bei **Offline local (Ollama)** fragt CamCraft Ollama bei jedem **Send**, was das genannte Modell kann. Ein Modell mit Werkzeugen ändert das Projekt. Ein Modell ohne Werkzeuge schlägt Änderungen vor, und Sie bestätigen jede einzelne. Ein Modell, das nicht chatten kann, wird abgelehnt, und die Meldung nennt seinen Namen. **Local Prompt-JSON** fragt immer vor jeder Änderung am Dokument nach. **Local Q&A (Read-Only)** führt keine Werkzeuge aus und zeigt ein Banner an. Diese beiden behalten ihren Modus bei jedem Ollama-Modell.

Der lokale Werkzeugsatz enthält `rename_operation`, `edit_tool` und `set_work_material`. Ein lokales Modell kann daher einen Arbeitsgang umbenennen, ein Werkzeug bearbeiten und den Werkstoff des Werkstücks festlegen. Für diese Werkzeuge gelten weiterhin die üblichen Prüfungen, die Bestätigung und das Rückgängigmachen.

**Offline only** befindet sich unter **Settings > AI** und wird in den Einstellungen der App gespeichert. Die Option sperrt Cloud-Voreinstellungen, bevor eine Anfrage die App verlässt. Der HTTP-Client beschränkt die Verbindung außerdem auf Loopback-Endpunkte. Ein externer Agent wird dadurch nicht konfiguriert: Legen Sie dessen Modell und Netzwerkrichtlinie separat fest.

### Andere lokale Laufzeitumgebungen: derzeitige Einschränkung

Die Anbieterbibliothek definiert diese Endpunkte:

| Laufzeitumgebung | Endpunkt | Einschränkung bei der Einrichtung im ausgelieferten Panel |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Die Basisadresse der Laufzeitumgebung ist http://127.0.0.1:8888. Im Panel gibt es dafür keine wählbare Voreinstellung. |
| LM Studio | http://localhost:1234/v1 | Im Panel gibt es dafür keine wählbare Voreinstellung. |
| llama-server | http://127.0.0.1:8080/v1 | Die Voreinstellung der Bibliothek für Werkzeugaufrufe setzt voraus, dass die Laufzeitumgebung mit **--jinja** startet. Im Panel gibt es dafür keine wählbare Voreinstellung. |

Das Panel hat kein Feld für den Endpunkt. Alle drei lokalen Auswahlmöglichkeiten im Panel verbinden sich mit Ollama. Wenn Sie Unsloth Studio, LM Studio oder llama-server starten, verbindet sich das Panel dadurch nicht damit. In dieser Version gibt es für diese Laufzeitumgebungen keine unterstützte Einrichtung im Panel. Verwenden Sie einen kompatiblen externen MCP-Agenten, wenn er Ihre Laufzeitumgebung unterstützt. Konfigurieren Sie diese Verbindung im externen Agenten. Das Flag **--jinja** gehört zu llama-server, nicht zu CamCraft.

### Was eine Chat-Runde im Modus Native sendet

Im Modus Native sendet jede Runde die Werkzeugliste und einen kurzen System-Prompt aus drei Teilen: die gemeinsamen MCP-Regeln (den Text, den `camcraft-cli mcp prompt` ausgibt), die Regeln des Chats und eine Zeile über das geöffnete Dokument. Die Chat-Regeln besagen, dass `params` ein einziges flaches Objekt ist, das nie in den Namen der Art eingeschlossen wird, dass `source` entweder `"stock"` oder ein Modell- oder Profilname aus dem Dokument ist, dass `edit_operation` statt Löschen und Hinzufügen zu verwenden ist und dass vor einem Löschen bei Ihnen nachzufragen ist. Die Dokumentzeile nennt die Einheiten, Modelle, Profile, Werkzeuge und Arbeitsgänge (die Arbeitsgänge mit ihrer Art), höchstens zwanzig Namen in jeder Liste und dann "and N more (see get_job)". Der Prompt ist auf 4,000 (viertausend) Zeichen begrenzt, weil er bei jeder Anfrage mitgesendet wird. Mit diesen Namen muss ein Modell weniger Namen und Parameterstrukturen erraten. Die Modi Prompt-JSON und Read-Only werden nicht geändert.

Bei **Offline local (Ollama)** richtet sich der Modus einer Runde nach dem Modell. Bevor der Worker die Werkzeugdaten der Anfrage aufbaut und solange die Voreinstellung keinen Modus fest vorgibt, fragt er Ollama einmal pro Runde nach dem Modell: Ein Modell mit Werkzeugen erhält Native, und ein Chat-Modell ohne Werkzeuge erhält Prompt-JSON. Ein Fehler bei dieser Abfrage beendet die Runde, und ein Modell, das nicht chatten kann, wird abgelehnt, und die Meldung nennt seinen Namen. **Local Prompt-JSON** und **Local Q&A (Read-Only)** behalten ihren eigenen Modus, und die Abfrage wählt nie den Nur-Lese-Modus. Die Anbieterliste hat eine einzige OpenAI-Zeile, **OpenAI (ChatGPT models)**.

### Externe MCP-Server in den Einstellungen

Die Einstellungsdatei kann in `externalMcpServers` externe MCP-Server auflisten. Jeder Eintrag hat eine `id` (den Namensraum seiner Werkzeuge, die dann `<id>__<tool>` heißen), ein `command`, das direkt ohne Shell gestartet wird, dessen `args` und `enabled`, das standardmäßig ausgeschaltet ist; CamCraft startet nur einen Eintrag mit `enabled: true`. CamCraft hat einen stdio-Client für diese Server, aber es gibt keine Einstellungsseite für sie, und das Chat-Panel verwendet sie noch nicht. Der Kindprozess erhält eine bereinigte Umgebung: Nur eine kurze Liste von Namen wird durchgelassen (PATH, HOME, USER, LANG, der temporäre Ordner und die Anzeige, mit ihren Windows-Entsprechungen), zusätzlich die Namen, die der Eintrag in `passEnv` auflistet. `passEnv` enthält nur Variablennamen, nie Werte. Eine Befehlszeile, die ein Geheimnis zu enthalten scheint, wird abgelehnt. Ein Eintrag kann außerdem `trustedHash`, `allowCloudData` und `allowReadOnlyAuto` enthalten; CamCraft speichert diese, wertet sie aber noch nicht aus. Ein Eintrag, den CamCraft ablehnt, wird aus der Liste weggelassen, die CamCraft verwendet, mit einem Hinweis beim Laden der Einstellungen. Die Datei behält den Text des Eintrags unverändert, bis Sie die Liste selbst bearbeiten.

## Einen externen Agenten verbinden

Folgen Sie [Einrichten eines MCP-Clients](@/guide/automate/mcp.md#setting-up-an-mcp-client) für die Pfade der installierten ausführbaren Dateien und vollständige Beispiele im Modus headless oder attached für Claude Code, Claude Desktop, Codex CLI und Cursor. Diese Seite erklärt auch Konfigurationsdateien, Anführungszeichen, Neustarts und Verbindungsfehler. Andere Clients, etwa Gemini CLI oder Antigravity CLI, benötigen Unterstützung für lokales stdio-MCP; verwenden Sie deren aktuelle Konfigurationsanleitung mit derselben Bridge.

Wählen Sie den Modus **attached** für einen Auftrag, den Sie mitverfolgen können. Die Einrichtung startet `camcraft-ui --mcp-port 7777`, dann startet der Client `camcraft-cli mcp --connect 127.0.0.1:7777` mit den installierten Pfaden. Der Agent nutzt das geöffnete Dokument und dessen Rückgängig-Verlauf mit. Der Headless-Modus hält ein separates Dokument, nicht das im Fenster. Bestätigen Sie die Verbindung vor einer Änderung mit der [ersten Prüfung](#first-check). Die App lauscht nur auf Loopback und bedient jeweils nur einen Client. Trennen Sie den ersten Client, bevor Sie einen weiteren verbinden. Ein untätiger Client wird nach fünf Minuten ohne vollständige Anfrage getrennt.

### Headless-Skripte

Für ein unabhängiges Dokument ohne App-Fenster registrieren Sie denselben Server nur mit dem Argument **mcp** oder starten Sie:

```text
camcraft-cli mcp
```

Der Server liest von der Standardeingabe eine JSON-RPC-Nachricht pro Zeile. Er schreibt die Protokollantworten auf die Standardausgabe. Ein Skript muss den Prozess während des gesamten Auftrags am Leben halten, die Anfragen der Reihenfolge nach senden und jede Antwort prüfen, bevor es eine davon abhängige Anfrage sendet.

Initialisieren Sie die Sitzung, senden Sie die Benachrichtigung „initialized“ und fordern Sie dann das aktuelle Schema an:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Die folgenden Beispiele sind einzelne `tools/call`-Anfragen. Ein externer Agent erzeugt sie normalerweise für Sie. Ein Headless-Skript kann sie direkt senden. Im Headless-Modus gibt es keine Bestätigungsabfrage im Panel, daher muss die Person, die das Skript ausführt, die Dateipfade und das Postprocessing kontrollieren. Speichern Sie das Projekt, bevor der Prozess endet, wenn Sie sein Dokument behalten müssen.

## Vier durchgearbeitete CAM-Aufgaben

Verwenden Sie für dieses Beispiel einen STEP-Haltewinkel mit ebener Bodenfläche einer Tasche. Prüfen Sie vor dem Start seine Einheiten, Ausrichtung und Abmessungen. Das Rohteil im Beispiel misst 100 × 60 × 25 mm, ist in XY zentriert und reicht von Z=0 bis Z=25. Es muss Ihr tatsächliches Bauteil umschließen. Passen Sie diese Abmessungen und das Werkstückkoordinatensystem an Ihren Rohling und Ihre Spannvorrichtung an. Verwenden Sie für die Übung ein neues Dokument.

Jeder JSON-Block unten ist eine eigene Anfrage. Ersetzen Sie den Modellpfad, den Katalognamen und die Feature-ID durch echte Werte aus Ihrer Sitzung. Die Anfragen zeigen die Werkzeugargumente; sie sagen nicht aus, dass eine bestimmte Halterung, ein bestimmter Fräser oder eine bestimmte Maschine sicher ist.

## 1. Ein Modell importieren und Aufspannung und Rohteil anlegen

Eingabe im Panel: „Importieren Sie bracket.step als bracket. Legen Sie eine Aufspannung namens Top an. Legen Sie ein quaderförmiges Rohteil von 100 mal 60 mal 25 mm fest. Setzen Sie den Werkstücknullpunkt in die Mitte der Oberseite. Zeigen Sie mir das Ergebnis und halten Sie an, bevor Sie einen Arbeitsgang hinzufügen.“

Der Import fragt nach Dateizugriff. Prüfen Sie den Pfad und wählen Sie **Allow**, oder **Deny**, wenn er falsch ist.

```json
{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"import_model","arguments":{"path":"/absolute/path/bracket.step","name":"bracket"}}}
```

```json
{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"add_setup","arguments":{"name":"Top"}}}
```

```json
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"set_stock","arguments":{"box":{"dx":100,"dy":60,"dz":25}}}}
```

```json
{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"set_wcs","arguments":{"stock_point":{"x":"center","y":"center","z":"max"}}}}
```

```json
{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Prüfen Sie im Fenster die aktive Aufspannung, die Lage des Modells, das Rohteil und das Werkstückkoordinatensystem. Eine neu deklarierte Aufspannung wird aktiv. Befehle für Rohteil und Werkstückkoordinatensystem wirken auf diese Aufspannung. Eine andere Modellposition erfordert eine andere Platzierung des Rohteils oder eine andere Ausrichtung; die Quaderabmessungen allein richten das Teil nicht aus.

## 2. Eine Tasche auf einer angeklickten Fläche bearbeiten, Werkzeugbahnen erzeugen und Warnungen lesen

Wählen Sie im Ansichtsfenster die ebene Bodenfläche der Tasche aus. Aktivieren Sie vor dem Senden **Attach selection**: „Fügen Sie auf dieser Fläche eine 2D-Tasche namens Pocket floor hinzu. Verwenden Sie einen geeigneten Schaftfräser aus dem Katalog. Erzeugen Sie den Arbeitsgang, prüfen Sie ihn und melden Sie jede Warnung. Führen Sie den Postprozessor nicht aus.“

Lesen Sie die tatsächliche Auswahl und sehen Sie sich die verfügbaren Werkzeuge und Parameter an:

```json
{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"get_selection","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"list_features","arguments":{"model":"bracket","kinds":["faces"],"limit":100}}}
```

```json
{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"list_tool_catalog","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"list_operation_types","arguments":{}}}
```

Verwenden Sie einen echten Katalognamen für einen Fräser, der in die Tasche passt. Der angezeigte Arbeitsgang **2D Pocket** verwendet die Art **Pocket**. Bestätigen Sie seine aktuellen Parameter in der zurückgegebenen Liste der Arbeitsgänge.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Kopieren Sie **model** und **id** der ausgewählten Fläche aus **geometry_picks**. Alternativ verwenden Sie die passende Flächenzeile aus `list_features`. Ersetzen Sie die ID unten; raten Sie nie eine ID. Kopieren Sie keinen Anzeigenamen (**name**) in das ID-Feld. Im Headless-Modus gibt es keine Auswahl im Ansichtsfenster; verwenden Sie daher die Feature-Liste und prüfen Sie die vorgesehene Geometrie vor dem Erzeugen.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Lesen Sie jeden Eintrag unter **findings**: **op**, **move**, **kind**, **message** und **blocks_post**. Befunde auf Programmebene haben unter Umständen keinen Arbeitsgang und keine Bewegung. Ein erfolgreich abgeschlossener Werkzeugaufruf beweist nicht, dass das Programm sicher ist. Beheben Sie blockierende Befunde und prüfen Sie die erzeugte Werkzeugbahn über dem Teil. Siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md).

## 3. Einen Parameter ändern und die Runde rückgängig machen

Lesen Sie zuerst `get_job` und das Parameterschema der Art. Notieren Sie den aktuellen Vorschub. Bitten Sie in einer separaten Runde im Panel: „Ändern Sie den Vorschub von Pocket floor auf 300 mm/min. Nehmen Sie keine andere Änderung vor. Nennen Sie mir den vorherigen und den neuen Wert.“

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Prüfen Sie den neuen Wert und den Status „veraltet“. Wählen Sie bei dieser abgeschlossenen Runde **Undo Turn**, um ihre Änderungen gemeinsam zurückzunehmen. Diese Schaltfläche ist nur verfügbar, solange die Änderungen der Runde die neuesten Einträge im Verlauf sind. Eine spätere manuelle Änderung deaktiviert sie; erwarten Sie nicht, dass sie spätere Arbeit überschreibt. Lesen Sie den Job erneut, um den ursprünglichen Vorschub zu bestätigen.

Bei einem externen Agenten nimmt `undo` den letzten Befehl zurück, nicht eine bestimmte Chat-Runde. In diesem Beispiel mit nur einer Änderung stellt ein Aufruf den Vorschub wieder her:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Senden Sie diesen Aufruf nicht zusätzlich, nachdem Sie **Undo Turn** verwendet haben. Er würde einen früheren Befehl rückgängig machen. Erzeugen und prüfen Sie nach einer Parameteränderung oder einem Rückgängigmachen neu, sobald der Arbeitsgang veraltet ist.

## 4. Ein Programm prüfen und G-Code mit dem Postprozessor nach Bestätigung im Panel ausgeben

Wählen Sie zuerst die richtige Maschine und den richtigen Postprozessor für die tatsächliche Steuerung. Prüfen Sie auf den Seiten zu Aufspannung und Maschine die Verfahrwege, Werkzeuge, Werkzeughalter, Spannvorrichtungen, den Werkstückversatz und die Grenzen. Auch Änderungen an der Maschine müssen genehmigt werden. Verwenden Sie nicht einfach einen bequemen Postprozessor, nur um eine Ablehnung zu beseitigen.

Eingabe im Panel: „Erzeugen Sie den Job neu und prüfen Sie das gesamte Programm. Erklären Sie jeden Befund. Wenn es die Prüfung besteht, schlagen Sie vor, bracket.nc mit dem von mir ausgewählten Postprozessor zu schreiben. Warten Sie auf meine Bestätigung.“

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Prüfen Sie für das gesamte Programm das Ergebnis **ok**, die Probleme unter **gate** und die **findings**. Beheben Sie zuerst alle blockierenden Befunde. Das nächste Beispiel verwendet Fanuc nur, wenn dies zur gewählten Maschine und Steuerung passt; andernfalls ersetzen Sie es durch den richtigen Namen eines integrierten Postprozessors oder durch Ihren .cps-Pfad.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Das Panel zeigt **Confirmation required**, das Werkzeug und seine Argumente. Prüfen Sie das Ziel und den Postprozessor. **Allow** erlaubt diese Anfrage; **Deny** lehnt sie ab. Die Ausgabe über den Postprozessor muss in der laufenden App immer genehmigt werden. Die Genehmigung umgeht die Prüfschranke des Postprozessors nicht. Ein veralteter Arbeitsgang, eine Konturverletzung, eine Kollision oder eine überschrittene Maschinengrenze führt weiterhin dazu, dass die Ausgabe verweigert wird.

Prüfen Sie die zurückgegebenen Dateipfade. Kontrollieren Sie das NC-Programm im G-Code-Viewer und fahren Sie es vor dem Zerspanen nach dem üblichen Verfahren Ihrer Werkstatt an der Maschine ein. Siehe [Ausgabe mit dem Postprozessor](@/guide/check-and-post/posting.md).

## Datenschutz und Fehlersuche

Cloud-Anfragen senden die Eingabe, die Werkzeugbeschreibungen sowie das Gespräch und die Werkzeugergebnisse an den ausgewählten Anbieter. Ein Modell kann über seine Werkzeuge Einzelheiten des Dokuments lesen. Verwenden Sie einen Cloud-Anbieter nur für Daten, die Sie an ihn senden dürfen. **Attach selection** muss ausdrücklich aktiviert werden. **Attach screenshot** ist deaktiviert, weil keine Aufnahme des Ansichtsfensters verfügbar ist. Der Offline-Modus (Offline only) regelt den Datentransport innerhalb der App, nicht andere Programme oder deren Netzwerkaktivität.

| Symptom | Was zu prüfen ist |
|---|---|
| Ein Modell kann keine Werkzeuge aufrufen | Bei einem Ollama-Modell ohne Werkzeuge verwendet CamCraft vorgeschlagene Änderungen, und Sie bestätigen jede einzeln. Wählen Sie ein Modell mit Werkzeugen, um diese direkt auszuführen. |
| Ein kleines Kontextfenster verliert frühere Details | Arbeiten Sie in kurzen Runden mit jeweils einer Aufgabe. Fragen Sie den aktuellen Job erneut ab und prüfen Sie die Antworten der Werkzeuge. Werten Sie eine unvollständige Antwort nicht als abgeschlossene Änderung. |
| Ein Fehler wegen abgelehnter Verbindung oder „could not be reached“ (nicht erreichbar) | Starten Sie zuerst die lokale Laufzeitumgebung oder den Listener der App. Prüfen Sie den genauen Host und Port. Die lokalen Voreinstellungen im Panel benötigen Ollama auf Port 11434. Die MCP-Brücke verwendet den separaten Port der App, in dieser Anleitung 7777. |
| HTTP 401 oder 403 oder ein abgelehnter Schlüssel | Prüfen Sie die genannte Umgebungsvariable oder das genannte Konto im Schlüsselbund, den Zugriff beim Anbieter und die Modell-ID. Ein veralteter Schlüssel in der Umgebung hat Vorrang vor dem Schlüsselbund. Starten Sie neu, nachdem Sie die Startumgebung geändert haben. Fügen Sie den Schlüssel nicht in das Gespräch ein. |
| „offline-only mode blocks cloud provider“ (der Offline-Modus sperrt den Cloud-Anbieter) | Wählen Sie eine lokale Voreinstellung, oder deaktivieren Sie Offline only, wenn die Cloud-Nutzung beabsichtigt ist. |
| Ein Werkzeug wird abgelehnt | Lesen Sie den dabei genannten Grund und prüfen Sie das aktuelle Dokument. Ein fehlgeschlagener Werkzeugaufruf ist keine erfolgreiche Änderung. |
| Ein Live-Agent kann kein Projekt öffnen | Öffnen Sie es selbst mit File > Open. Live-Sitzungen verweigern das Ersetzen des Dokuments über `open_project`. |

Einige Lesewerkzeuge wie `list_features` akzeptieren `compact`, um die Antworten klein zu halten, und lokale Modelle erhalten einen kleineren Kernsatz an Werkzeugen. Diese Anleitung beschreibt die Bedienelemente, Flags und Werkzeuge, die ausgeliefert wurden.

<a id="first-check"></a>

## Erste Prüfung

Prüfen Sie bei einem externen Client zuerst den Status des CamCraft-Servers und dessen Werkzeugliste. Das Auflisten der Werkzeuge (`tools/list`) erfordert keine Modellanfrage und keinen kostenpflichtigen Aufruf beim Anbieter. Wenn Sie eine Agenten-Eingabe verwenden, kann dessen Anbieter dieses Gespräch in Rechnung stellen:

> Verwenden Sie nur den CamCraft-Server. Listen Sie seine Werkzeuge auf und rufen Sie dann `list_operation_types` mit `{}` auf. Melden Sie die verfügbaren Arbeitsgangarten. Importieren, ändern, erzeugen oder speichern Sie nichts und geben Sie nichts über den Postprozessor aus.

Erfolg bedeutet eine nicht leere Werkzeugliste und ein Ergebnis mit Arbeitsgangarten, Parametern und Standardwerten, nicht nur die Aussage des Modells, es sei verbunden. Rufen Sie im angebundenen Modus (attached) außerdem `get_job` auf und vergleichen Sie dessen Aufspannung mit dem geöffneten Fenster. Dieser Aufruf liest nur. Im Headless-Modus ist ein leerer, unabhängiger Job normal. Keine der beiden Prüfungen beweist, dass ein Bearbeitungsprogramm sicher ist. Bei Fehlern nutzen Sie die [Verbindungsdiagnose](@/guide/automate/mcp.md#connection-diagnostics). Für das Panel in der App verwenden Sie die nur lesende Eingabe zum aktuellen Job in der Anbietereinrichtung oben; die Konfiguration des externen Clients konfiguriert AI Chat nicht.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
