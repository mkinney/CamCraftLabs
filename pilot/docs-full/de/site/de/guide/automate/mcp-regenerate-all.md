+++
title = "Alles über einen Agenten neu erzeugen"
description = "Alle Werkzeugbahnen des Programms über MCP neu aufbauen, als ein einziger Rückgängig-Schritt."
weight = 4
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Ein Agent, der mit dem [MCP-Server](@/guide/automate/mcp.md) verbunden ist, kann das ganze Programm neu aufbauen, wie **Regenerate all** in der App:

```
generate { "all": true }
```

- Jeder Arbeitsgang des Programms wird in der Reihenfolge des Programms neu erzeugt, ob er aktuell ist oder nicht.
- Der ganze Aufruf ist ein einziger Rückgängig-Schritt: Ein `undo` stellt alle früheren Ergebnisse wieder her.
- Ein abgelehnter Arbeitsgang bricht den Aufruf nicht ab. Die Fehlermeldung nennt jeden abgelehnten Arbeitsgang, je eine Zeile, und dann `generated: A, B` mit den Arbeitsgängen, die erzeugt wurden.
- `all` kann nicht zusammen mit `name` angegeben werden. `all: false` entspricht einem einfachen `generate`, das die bereits aktuellen Arbeitsgänge überspringt.

Im Modus **Headless** (`camcraft-cli mcp`) läuft der Aufruf im Hintergrund-Worker, ein Arbeitsgang nach dem anderen, und schreibt nichts, bis der letzte fertig ist:

- Ein `notifications/cancelled` für den Aufruf lässt das Dokument so, wie es war.
- Eine Änderung am Dokument oder ein Rückgängig während des Laufs verwirft den ganzen Aufruf (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Ein zweites `generate` wird abgelehnt, während der Aufruf läuft.

Im verbundenen Modus (`--connect`) läuft der Aufruf synchron.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
