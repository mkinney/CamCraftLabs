> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# CamCraft starten: Optionen und Umgebungsvariablen

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Führen Sie `camcraft-ui --help` aus, um jede Startoption und jede Umgebungsvariable auszugeben. Es öffnet sich kein Fenster. `camcraft-ui --version` gibt die Version aus.

Eine Option kann als `--option value` oder als `--option=value` folgen. Eine Option hat Vorrang vor ihrer Umgebungsvariablen. Eine Option, die das Programm nicht kennt, ergibt einen Fehler, der sie nennt. Das Programm startet in diesem Fall nicht.

## Optionen

| Option | Wert | Umgebungsvariable | Standard | Was sie bewirkt |
|---|---|---|---|---|
| `--help`, `-h` | keine | keine | aus | Gibt den Hilfetext aus und beendet das Programm. |
| `--version` | keine | keine | aus | Gibt die Version aus und beendet das Programm. |
| `--headless` | keine | keine | aus | Läuft ohne Fenster: eine kurze Selbstprüfung der 3D-Ansicht. Mit einer Datei öffnet der Lauf diese Datei und zeichnet sie anstelle des Beispiels; eine Datei, die sich nicht öffnen lässt, lässt den Lauf fehlschlagen. |
| `--ui` | `<name>` | keine | `egui` | Wählt die Oberfläche. Es gibt nur `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` oder `gl` | `CAMCRAFT_GPU_BACKEND` | automatisch | Probiert dieses Grafiksystem zuerst. |
| `--gpu` | Teil eines Adapternamens | `CAMCRAFT_GPU` | automatisch | Verwendet die Grafikkarte, deren Name diesen Text enthält. |
| `--mcp-port` | Portnummer | `CAMCRAFT_MCP_PORT` | aus | Öffnet den MCP-Server für KI-Agenten an diesem lokalen Port. |
| `--mcp-idle-timeout` | ganze Sekunden (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Leerlauffenster für Live-MCP-Clients und authentifizierte Clients der UI-Verbindung. `0` deaktiviert den Ablauf bei Leerlauf und die Grenze für die Freigabe der Sitzung. Eine `--mcp-port`-Sitzung ohne Token wird nach 30 Minuten freigegeben (oder nach diesem Fenster, wenn es länger ist), wenn sich ein anderer Client verbindet. Ein Client in der Warteschlange, der vor einem sauberen Schließen eine Nachricht gesendet hat, zählt weiterhin als wartend. Für das Hello der UI-Verbindung gilt weiterhin die Frist von fünf Sekunden. |
| `--no-activate` | keine | keine | aus | Zeigt das Fenster, macht es aber nicht zum Vordergrundfenster. Das Fenster mit dem Fokus behält ihn. |
| `--minimized` | keine | keine | aus | Startet mit minimiertem Fenster. Es nimmt den Fokus nicht und verdeckt kein anderes Fenster. Das setzt auch `--no-activate`. |
| `--read-only` | keine | keine | aus | Öffnet die Projektdatei schreibgeschützt. Speichern überschreibt die Datei nicht: Es öffnet Speichern unter, das Ihre eigene Kopie schreibt. Die Titelleiste zeigt schreibgeschützt an. Änderungen sind erlaubt. Eine Modelldatei wird wie üblich importiert. |

## Umgebungsvariablen ohne Option

| Variable | Standard | Was sie bewirkt |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Wie viel das Protokoll ausgibt. `RUST_LOG` ist der Ersatzwert. |
| `CAMCRAFT_CONFIG_DIR` | Ordner der Benutzereinstellungen | Ordner für die Liste der zuletzt geöffneten Dateien. |
| `CAMCRAFT_MACHINES` | Ordner der Benutzerdaten | Ordner für die Maschinendateien des Benutzers. |
| `CAMCRAFT_FIXTURES` | Ordner der Benutzerdaten | Ordner für die Spannvorrichtungsbibliothek des Benutzers. |
| `CAMCRAFT_THEMES` | `assets/themes` neben dem Programm | Ordner, der die Theme-Dateien enthält. |

Die Tabelle der Optionen steht in `crates/ui/src/cli_options.rs`. Der Hilfetext und die Optionsprüfung lesen beide diese Tabelle.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28de%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=de&commit=485ba2026fa8702e87091060be95f53cab10e857) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28de%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=de&commit=485ba2026fa8702e87091060be95f53cab10e857).
