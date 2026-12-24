+++
title = "Releases"
description = "Versionen, Issues, Pull-Requests und der Release-Cut."
weight = 4
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

## Versionen

Die Versionen folgen der semantischen Versionierung, abgeleitet aus den Commits des Cut-Bereichs (Conventional Commits: `feat:`, `fix:`, `docs:` und so weiter). Der Bereich reicht vom vorherigen Tag bis zum Abzweigpunkt, zuzüglich der in den Cut kopierten Fehlerbehebungen:

| Commits des Cut-Bereichs | Release |
|---|---|
| eine inkompatible Änderung (`feat!:`, `fix!:` oder ein `BREAKING CHANGE:`-Footer) | Major (Minor, solange die Major-Version 0 ist) |
| irgendein `feat` | Minor |
| nur `fix`, `perf` oder `refactor` | kein eigenes Release; wird mit dem nächsten Minor-Release ausgeliefert |
| nur `docs`, `test`, `ci`, `build` oder `chore` | kein Release |

Nur Minor- und Major-Releases werden erstellt, als `vX.Y.0`-Tags.

## Vom Issue bis zu main

Die Arbeit wird als GitHub-Issues verfolgt, ausgewählt nach Priorität von `P1` bis `P9`, die niedrigere Nummer zuerst (`P1` unsichere oder falsche Ausgabe, ein Absturz oder Datenverlust; `P2` ein defekter `main` oder eine Regression ohne Workaround; `P3` falsches Verhalten mit Workaround; `P4` bis `P9` geplante Arbeiten, Erweiterungen, Feinschliff und spätere Ideen), und nach Aufwand gewichtet (`effort:low` bis `effort:max`).

1. Das Issue mit einem Kommentar **für sich beanspruchen**, bevor Sie Code schreiben.
2. Vom neuesten `main` **einen Branch anlegen** (`issue/<N>-<short-name>`).
3. Das Problem **beheben**, mit einem Test, der die Änderung absichert, und jede getroffene Entscheidung in `docs/decisions/<N>-<slug>.md` festhalten.
4. Die Änderung mit `cargo xtask gate quick` **durch das Gate prüfen**.
5. **Einen Pull-Request als Entwurf öffnen**, der angibt, was geändert wurde, wie es getestet wurde, was nicht erprobt wurde, eine `Changelog:`-Zeile enthält und mit `Fixes #N` endet (oder mit `Refs #N` bei Teilarbeiten).
6. Der PR wird als bereit markiert, sobald seine Gates bestanden sind, und dann von einem Reviewer **geprüft**, der ihn nicht geschrieben hat. `main` ist geschützt: Jede Änderung gelangt nur über einen Pull-Request dorthin, ausschließlich mit Merge-Commits.

Ein `fix`-, `perf`-, `refactor`- oder `feat`-PR wird gemergt, sobald sein Review ohne Beanstandungen ist, auch ein inkompatibler. Manche Änderungen warten zusätzlich auf den Maintainer, etwa eine, die eine Regel der Agenten lockert, ebenso manche Pull-Requests von außen.

## Der Release-Cut

Ein Cut läuft so ab: abzweigen, Gate, taggen, zurückmergen. In `main` wird währenddessen weiter gemergt.

1. **Cut-Liste.** Der Maintainer entscheidet, welche offenen Issues und Pull-Requests der Cut enthält. Jeder aufgelistete Pull-Request, auf den der Cut wartet, auch ein inkompatibler, wird zuerst in `main` gemergt.
2. **Abzweigpunkt.** Der Branch `release/vX.Y.0` beginnt bei einem Commit von `main`. Er erhält die Release-Commits und die Kopien der Fehlerbehebungen für den Cut. Die Release-Commits: `cargo xtask decisions --version X.Y.0` fasst die Entscheidungsdateien in `RECOMMENDED.md` zusammen; die Release Notes, die `CHANGELOG.md`-Zeilen, das Mitwirkenden-Manifest und die Snapshot-Referenzen werden geschrieben; danach committet `cargo xtask release --version X.Y.0 --no-tag --skip-gate` die Versionserhöhung. Eine Fehlerbehebung, die der Cut benötigt, wird zuerst in `main` gemergt und mit `git cherry-pick -x` kopiert.
3. **Release-Gate.** Der Workflow `cut.yml`, Stage `gate`, führt die Release-Gate-Stufe auf dem Release-Branch auf einem selbst gehosteten Runner aus.
4. **Release-PR** `chore(release): X.Y.0`, vom Release-Branch nach `main`. Er wird vor dem Tag geprüft und zurückgehalten, bis das Tag existiert.
5. **Tag.** `cut.yml`, Stage `tag`, taggt die durch das Gate geprüfte Spitze des Release-Branch als `vX.Y.0` und den Abzweigpunkt als `split/vX.Y.0` und startet `release.yml`. Dieser Workflow baut die Release-Pakete, veröffentlicht das GitHub-Release mit seinen Assets und baut und veröffentlicht diese Website aus demselben getaggten Stand.
6. **Zurückführen.** Nach dem Tag wird der Release-Pull-Request mit einem Merge-Commit in `main` zusammengeführt.

Jedes Release überschreibt die Website, sodass sie immer das neueste Release dokumentiert; ältere Versionen bleiben auf der [Release-Seite](https://github.com/NeoTech/Camcraft/releases).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
