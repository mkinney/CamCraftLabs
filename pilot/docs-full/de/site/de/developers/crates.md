+++
title = "Crate-Übersicht"
description = "Die Crates des Workspace und ihre Abhängigkeiten untereinander."
weight = 1
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

CamCraft ist ein Cargo-Workspace. Jede Crate deckt genau einen Aufgabenbereich ab.

| Crate | Paket | Aufgabe |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Netze, Slicing, 2D-Bereiche, Netzreparatur |
| `crates/cl` | `camcraft-cl` | Der Strom der Cutter-Location-Bewegungen (CL) |
| `crates/tools` | `camcraft-tools` | Werkzeugbibliothek und Werkzeuggesetze |
| `crates/motion` | `camcraft-motion` | Werkzeugbahngeneratoren: 2D, 3D, Bohren, Mehrachsbearbeitung, Drehen |
| `crates/sim` | `camcraft-sim` | Rohteilsimulation und Verifizierer |
| `crates/simview` | `camcraft-simview` | Das eigenständige Binary `camcraft-sim`: `cl` führt die Schnitte einer CLFile in einem Rohteilquader aus; `check` beurteilt eine vom Postprozessor ausgegebene 3-Achs-G-Code-Datei anhand einer Maschinendatei, eines Postprozessors und des Rohteils. Das Feature `window` ergänzt `camcraft-sim-window`, das diese Prüfung neben dem Programm anzeigt |
| `crates/post` | `camcraft-post` | Die Engine für `.cps`-Postprozessoren und das eigenständige Binary `post` |
| `crates/kernel` | `camcraft-kernel` | Die Nahtstelle zum B-Rep-Kernel: ein schlankes Trait `Kernel` (Grundkörper, boolesche Operationen, Versatz, Verrundungen, Messen) und der Prüfstand, der mögliche Engines vergleicht |
| `crates/gcode` | `camcraft-gcode` | Parser für 3-Achs-G-Code zum Fräsen (RS-274/NGC, ISO 6983) in CL-Werkzeugbahnen |
| `crates/nclint` | `camcraft-nclint` | Prüft vom Postprozessor ausgegebenen G-Code gegen Regeln für CNC-Steuerungsdialekte (JSON-Daten, die die Handbücher der CNC-Steuerungen zitieren); typisierte Lint-Befehle und das CLI-Binary `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Die Stufentypen eines 2D-Werkzeugbahnplaners (Bereich, Leitkurven, Lastregelung, Reihenfolge, Verbindung, Eintauchen und Werkzeugaustritt) und ihre Gesetze |
| `crates/gpu` | `camcraft-gpu` | Die Nahtstelle für GPU-Berechnungen ohne Anzeige: Geräterichtlinie, Prüfung der Gerätefähigkeiten, CPU-Fallback |
| `crates/i18n` | `camcraft-i18n` | Oberflächensprachen: der Katalog, sein Parser und die Nachschlage-Nahtstelle `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Das Designsystem der Anwendungshülle: Theme-Tokens und -Dateien, Kontrastprüfungen, das Binary `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Dokumentmodell auf einer Flecs-ECS-World, Befehle mit Rückgängig/Wiederholen, Arbeitsgänge, Postprozessorausgabe, das Binary `camcraft-cli` und sein MCP-Server |
| `crates/ui` | `camcraft-ui` | Die egui-Desktopoberfläche |
| `xtask` | `xtask` | Projekt-Tooling: die Testgates, Paketierungs- und Release-Schritte |

`assets/` enthält die Postprozessoren (`assets/posts/*.cps`), Maschinendefinitionen (`assets/machines/*.mch`), UI-Symbole, Schriften und Themes. `testdata/` enthält die Testmodelle.

## Schichtenaufbau

Der Schichtenaufbau ist streng: **ui → app → flecs**. UI-Panels, Widgets und Dialoge greifen nie direkt auf die ECS-World zu; sie reihen Befehle in eine Warteschlange ein, und nur Befehle und Systeme der App-Schicht rufen Flecs direkt auf. ECS-Komponenten werden an einer einzigen Stelle deklariert, in `crates/app/src/schema.rs`, und beim Start für jedes Binary registriert.

## Code-Struktur

- Quelldateien bleiben unter etwa 400 Zeilen; eine wachsende Datei ist entlang ihrer fachlichen Nahtstelle zu teilen. Postprozessor-Skripte sind ausgenommen: Eine `.cps`-Datei ist ein einziges Skript, das die Postprozessor-Engine als Ganzes ausführt.
- Jedes Modul beginnt mit einem einzeiligen Herkunftskommentar: was es implementiert und nach welcher öffentlichen Quelle es geschrieben wurde.
- Keine plattformspezifischen Annahmen im Kerncode: Derselbe Quellcode lässt sich unter Windows, Linux und macOS bauen.

## Nie abstürzen, nie die Kontur verletzen

Die erste Regel des Projekts: Die Ausgabe ist korrekt, oder sie wird mit einer Diagnosemeldung verweigert. `unwrap()`, `expect()` und `panic!()` werden außerhalb von Tests nicht verwendet; Fehler werden behandelt oder weitergereicht. Entartete Eingaben (Dreiecke mit der Fläche null, defekte STEP-Dateien, unsinnige Toleranzen) führen zu einer sauberen Fehlermeldung, nicht zu einem Absturz oder Hängenbleiben. Alles, was eine Kollisionsprüfung oder Simulation als unsicher markiert, sperrt die Postprozessorausgabe.

## Clean Room

CamCraft implementiert für Benutzer sichtbares Verhalten (Arbeitsgangtypen, Parameter, Arbeitsablauf) neu, auf Grundlage öffentlicher Dokumentation, von G-Code-Normen (RS-274, ISO 6983) und Zerspanungshandbüchern. Weder Code noch Texte, Symbole, Werkzeugbibliotheken oder Postprozessoren von Herstellern werden gelesen oder kopiert, und neue Werkzeugbahnalgorithmen werden nach veröffentlichter Fachliteratur geschrieben. Das vollständige Protokoll steht in `AGENTS.md`.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
