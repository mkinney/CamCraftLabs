+++
title = "Befehle und Rückgängig"
description = "Jede Änderung am Dokument ist ein Befehl, der rückgängig gemacht werden kann."
weight = 2
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

## Alles ist ein Befehl

Eine Änderung am Dokument ist nie ein direktes Schreiben eines Felds durch die UI. Sie ist ein **Befehl**: ein Wert, der weiß, wie er sich auf die ECS-Welt anwendet und wie er sich exakt umkehrt.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Der Verlauf (`History` in `crates/app/src/commands/mod.rs`) ist ein linearer Undo/Redo-Stapel ausgeführter Befehle und die einzige maßgebliche Quelle dafür, was Rückgängig (Ctrl+Z, Cmd+Z unter macOS) und Wiederholen (Ctrl+Y, Cmd+Y unter macOS) tun können. Das Ausführen eines neuen Befehls leert den Redo-Stapel. Der Verlauf merkt sich auch die Tiefe beim letzten Speichern, sodass das Dokument wieder als unverändert gilt, wenn bis zum gespeicherten Stand rückgängig gemacht wird.

Beispiele: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Flüchtiger Zustand der Ansicht (Hover, Kamera, Vorschau beim Ziehen, Wiedergabeposition der Simulation) ist Immediate-Mode und kann nicht rückgängig gemacht werden.

## Beim Erzeugen validieren

Ein Befehl prüft seine Eingabe, wenn er erzeugt wird, nicht wenn er ausgeführt wird. Ein fehlerhaftes Rohteil, ein leerer Name einer Aufspannung oder eine Änderung ohne Wirkung wird mit einem `CommandError` abgelehnt, der das Problem benennt. So gelangt eine ungültige Eingabe nie in den Verlauf, und `apply` / `invert` sind einfache Schreibvorgänge, die nicht auf halbem Weg fehlschlagen können.

## Befehle werden mit einem MCP-Werkzeug ausgeliefert

`camcraft-cli mcp` führt einen Model-Context-Protocol-Server aus, über den ein KI-Agent CamCraft steuern kann; dessen Werkzeuge (in `crates/app/src/mcp/`) rufen dieselben rückgängig machbaren Befehle auf, die auch die GUI verwendet. Wie man ihn startet und verwendet, steht in der [Anleitung zu KI-Agenten (MCP)](@/guide/automate/mcp.md). Ein Pull-Request, der einen für Benutzer sichtbaren Befehl hinzufügt, fügt auch dessen MCP-Werkzeug hinzu oder legt dafür ein Folge-Issue an.

## Löschen gibt alles frei

Das Löschen einer Entität gibt jede daran angehängte Ressource frei, zum Beispiel die zwischengespeicherte Werkzeugbahn und die Restmaterial-Netze eines gelöschten Arbeitsgangs. Ein Leck wird als kritischer Fehler behandelt.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
