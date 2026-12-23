+++
title = "Testgates"
description = "Drei Gate-Stufen, lokal ausgeführt mit cargo xtask gate."
weight = 3
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Tests laufen lokal, unter jedem Betriebssystem, über einen einzigen Befehl aus der Crate `xtask/` des Workspace: `cargo xtask gate <tier>`. Es gibt drei Stufen, sodass eine Änderung nie durch stundenlange Tests aufgehalten wird, die nichts mit ihr zu tun haben. Eine separate leichte Testspur dient dem Review.

| Stufe | Wann | Was ausgeführt wird | Zielwert |
|---|---|---|---|
| `quick` | bei jeder Änderung | nur die Test-Binaries und Testfunktionen, die der Diff berührt, im Debug-Modus | höchstens 5 Minuten |
| `batch` | vor einem Stapel von Commits | jede Debug-Testsuite außer den langsamen, die UI-Testsuites und clippy | höchstens 20 Minuten |
| `release` | bei einem Release-Cut | alles, einschließlich der ignorierten schweren Testspuren im Release-Modus | so lange, wie es dauert |

`cargo xtask gate light` führt beim Review und beim Mergen die leichten Zwillinge der schweren Tests (kleinere Testdaten oder reduzierte Sätze) im Release-Modus aus.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Die Protokolle werden in `gate-logs/<tier>-<timestamp>/` abgelegt. Die Skripte `scripts/gate.ps1` (PowerShell) und `scripts/gate.sh` (bash) sind dünne Wrapper, die an `cargo xtask gate` weiterleiten. Der Befehl `cargo xtask gate` selbst ist unter Windows, macOS und Linux derselbe.

## Die Änderung testen, nicht alles

Eine Fehlerbehebung wird durch die Tests nachgewiesen, die sie absichern, einzeln ausgeführt. Eine ganze Testsuite läuft nur, wenn die Änderung etwas berührt, das diese Suite abdeckt; der Kopf jeder Suite nennt die Module, die sie abdeckt (ihre Gate-Zuordnung), und `quick` wählt die Suites anhand dieser Zuordnungen aus.

## Wo die Tests liegen

- `crates/app/tests/`: App- und Befehlstests, mit gemeinsam genutzten Testdaten und Hilfen in `tests/common/`.
- `crates/ui/tests/`: UI-Tests, die die echte Anwendung starten; führen Sie sie mit dem Arbeitsverzeichnis `crates/ui` aus.
- Jede andere Crate bringt ihre eigenen Tests mit. Golden-Ausgaben (Referenzausgaben) für Werkzeugbahn und G-Code liegen unter `tests/golden/`.
- Tests, die im Debug-Modus mehr als etwa eine Minute dauern, sind mit `#[ignore]` markiert, wobei ihre schwere Testspur genannt ist, und laufen in der Release-Stufe.
- UI-Pixel-Snapshots laufen nur in der Release-Stufe. Ein Pull-Request ändert nie eine Snapshot-PNG-Datei; strukturelle Tests prüfen, was jeder Snapshot absichert, als Text, der unter jedem Betriebssystem gilt.

## GitHub Actions

Die Actions-Minuten sind budgetiert, und ein Pull-Request startet von sich aus keinen Lauf. Jeder Push auf `main` führt die Stufe batch auf einem selbst gehosteten Runner aus (`post-merge.yml`). `release.yml` baut und veröffentlicht ein Release (und diese Website) aus einem `vX.Y.0`-Tag. Ein einfacher, von Hand auf einem Branch gestarteter Lauf baut zur Prüfung und veröffentlicht nichts; ein von Hand auf einem `vX.Y.0`-Tag gestarteter Lauf veröffentlicht, so wie es auch die Tag-Stage von `cut.yml` tut. Ein `site_only`-Lauf von einem `site/*`-Branch stellt die Website ohne Release bereit. Der Cut-Workflow (`cut.yml`) und der Testlauf für Pull-Requests (`pr-test.yml`) werden von Hand gestartet und verwenden selbst gehostete Runner.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
