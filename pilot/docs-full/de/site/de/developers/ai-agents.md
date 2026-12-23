+++
title = "Mitwirken mit KI-Agenten"
description = "Erste Schritte mit Claude Code bei CamCraft, der Ablauf vom Issue bis zum Merge und was wir beim Betrieb von Agenten auf mehreren Rechnern gelernt haben."
weight = 5
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Die meisten Änderungen an CamCraft werden von KI-Coding-Agenten (Claude Code, Codex und anderen) geschrieben, die Mitwirkende auf ihren eigenen Rechnern betreiben. Diese Seite behandelt die praktische Seite: wie man anfängt, wie die Arbeit von einem Issue bis nach `main` läuft und auf welche Stolperfallen wir gestoßen sind. Die Regeln selbst stehen in [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); wo diese Seite und `AGENTS.md` voneinander abweichen, gilt `AGENTS.md`.

Fragen und Abstimmung laufen über den [CamCraft-Discord](https://discord.gg/bBWjkAgX5).

## Ihre erste Stunde

1. **Sagen Sie Hallo** im [CamCraft-Discord](https://discord.gg/bBWjkAgX5): welche CNC-Maschine Sie haben und woran Sie arbeiten möchten.
2. **Was Sie brauchen:**
   - ein GitHub-Konto und die [GitHub CLI](https://cli.github.com/) mit erfolgter Anmeldung (`gh auth login`) – Agenten verwenden sie, um Issues zu lesen und PRs zu öffnen;
   - [Rust](https://rustup.rs/) stable und `git`; unter Linux benötigt der GUI-Build außerdem `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` und `libx11-dev` (Namen unter Debian/Ubuntu);
   - einen KI-Coding-Agenten. Claude Code benötigt einen kostenpflichtigen Claude-Tarif oder API-Guthaben; ein Pro-Tarif reicht für den Einstieg, für intensivere Nutzung braucht man einen Max-Tarif. Andere Agenten (Codex und ähnliche) funktionieren auch – sie lesen dieselbe `AGENTS.md`;
   - freien Speicherplatz: etwa 30 GB für den Anfang, mehr für jeden zusätzlichen Worktree (siehe unten).
3. **Forken, klonen, bauen:** Forken Sie `NeoTech/Camcraft` auf GitHub, klonen Sie Ihren Fork, fügen Sie das Original als `upstream` hinzu und sehen Sie es dann laufen:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Der erste Build dauert eine Weile; spätere sind schnell. Der Skill `/fork-sync` hält `main` und die Prozessdateien Ihres Forks auf dem Stand des Projekts.
4. **Ein erstes Issue finden:** offene, von niemandem beanspruchte Bugs mit einem Label für geringen Aufwand – [P3/P7-Bugs, Aufwand low oder medium](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Lesen Sie das Issue und seine Kommentare und beanspruchen Sie es dann mit einem Kommentar.
5. **Lassen Sie Ihren Agenten die Arbeit machen:** In Claude Code führt `/work-issue <number>` den gesamten unten beschriebenen Ablauf aus. Lesen Sie den Entwurfs-PR des Agenten, bevor Sie ihn als bereit markieren.

## Erste Schritte mit Claude Code

1. Installieren Sie [Claude Code](https://claude.com/claude-code) und eine Rust-stable-Toolchain, dann forken und klonen Sie das Repository.
2. Starten Sie Claude Code im Klon. Es liest `AGENTS.md` automatisch, und die Projekt-Skills in `.claude/skills/` stehen als Slash-Befehle zur Verfügung:
   - `/work-issue` – ein Issue beanspruchen, vom neuesten `main` abzweigen, es mit einem Pinning-Test beheben, das schnelle Gate ausführen, einen Entwurfs-PR öffnen.
   - `/gh-issues` – Issues so lesen, anlegen und aktualisieren, wie es das Projekt erwartet.
   - `/gate` – eine Stufe des Test-Gates ausführen.
3. Optional: CamCraft hat einen MCP-Server (`camcraft-cli mcp`), sodass ein Agent ein CAM-Dokument ohne Oberfläche steuern kann, um einen Bug zu reproduzieren oder ein Ergebnis zu prüfen ([KI und Automatisierung](@/guide/automate/ai.md)).

Eine gute erste Aufgabe ist ein Issue mit `P3` oder `P7` und mit `effort:low` oder `effort:medium`. Bugs (`P1`-`P3`) sind immer am willkommensten.

## Vom Issue bis nach `main`

1. **Sehen Sie zuerst nach, was offen ist.** Bevor Sie beginnen, durchsuchen Sie die offenen PRs und Issues nach derselben Änderung: eine andere Nummer für denselben Bug oder ein PR, der dieselben Dateien ändert (`gh pr list --state open --json number,title,files`). Wenn schon jemand daran arbeitet, kommentieren Sie dort, anstatt eine zweite Kopie zu beginnen – zwei PRs für eine Änderung können nicht beide übernommen werden.
2. **Auswählen und beanspruchen.** Die offenen Issues sind die Arbeitsliste, nach Priorität geordnet (`P1` zuerst; `P?` ist zurückgestellt, lassen Sie es liegen). Beanspruchen Sie ein Issue mit dem Kommentar `claimed: <who> · <plan>` – ein Kommentar ist eine Beanspruchung. Lesen Sie zuerst die Kommentare: Eine noch gültige Beanspruchung durch eine andere Person bedeutet, dass das Issue vergeben ist.
3. **Vom neuesten `main` abzweigen**, ein Issue pro Branch, idealerweise ein Git-Worktree pro Issue.
4. **Mit einem Pinning-Test beheben** – einem Test, der vor der Korrektur fehlschlägt und danach erfolgreich ist. Führen Sie das schnelle Gate aus: `cargo xtask gate quick --base main`.
5. **Öffnen Sie einen Entwurfs-PR.** Die Beschreibung wird von den Reviewern geprüft, geben Sie also gleich beim ersten Mal alles an:
   - was sich geändert hat, die Messwerte (Zahlen, vorher und nachher), die Namen der Pinning-Tests und was *nicht* ausgeführt bzw. erprobt wurde;
   - `Changelog:` mit einer Zeile (oder `none` bei Dokumentation/Tests);
   - `Fixes #N` (oder `Refs #N` bei Teilarbeit);
   - `Process change: yes`, wenn Sie eine Prozessdatei angefasst haben (`AGENTS.md`, `.claude/`, `xtask/`, die Gate-Skripte);
   - **Vorher/Nachher-Screenshots** für jede sichtbare Änderung der Oberfläche, als Bilder auf einem Branch Ihres Forks, der nur Bilder enthält (niemals im PR-Branch selbst);
   - eine Begründung für jedes neue Test-Binary auf oberster Ebene (oder fügen Sie den Test einer vorhandenen Suite hinzu).
6. **Als bereit markieren**, wenn das Gate grün und die Beschreibung vollständig ist.
7. **Review.** Die Reviewer des Projekts prüfen den PR: Sie bauen ihn mit `main` zusammengeführt, führen die von ihm berührten Tests aus und lesen ihn anhand der Projektregeln. Änderungen, die den ausgegebenen G-Code, Kollisionen, die Simulation oder die Geometrie beeinflussen können, erhalten eine gründlichere Sicherheitsprüfung. Die Befunde kommen als PR-Kommentar zurück; beheben Sie sie auf demselben Branch mit einem einfachen Push (niemals Force-Push).
8. **Merge.** Sobald das Review ohne Befund ist, führen die Maintainer den Merge durch. Wenn sich `main` weiterbewegt hat und Ihr PR Konflikte hat, mergen Sie `main` in Ihren Branch, wenn Sie darum gebeten werden – Sie müssen nicht jedem Merge hinterherlaufen.

**Eine Serie beginnt mit ihrer Grundstruktur.** Wenn ein Feature mehrere aufeinander aufbauende PRs braucht, öffnen Sie zuerst den ersten und geben Sie an, dass er eine Serie beginnt. Wenn er eine Struktur festlegt, auf der andere aufbauen (einen Typ, ein Dateiformat, eine API, ein Feld der Projektdatei), erhält er ein Design-Review, bevor die späteren Teile übernommen werden – das ist billiger, als fünf PRs zu überarbeiten.

Fehlende Unterlagen (Screenshots, `Process change:`, `Changelog:`) sind der häufigste Grund für eine zweite Review-Runde. Zehn Sekunden für die Beschreibung sparen eine Stunde erneutes Review.

## Tipps und Stolperfallen

- **Speicherplatz.** Jeder Worktree hat sein eigenes `target/`: 10-25 GB bei einem normalen Build und 150-200 GB, sobald die aufwendigen Testläufe im Release-Modus darin gelaufen sind. Entfernen Sie einen Worktree, sobald sein PR gemergt ist (`git worktree remove`), und behalten Sie den freien Speicherplatz im Auge, wenn Sie mehrere Agenten betreiben.
- **Kompilier-Cache.** [sccache](https://github.com/mozilla/sccache) macht einen neuen Worktree günstig: `cargo xtask gate` verwendet es automatisch, wenn es im `PATH` liegt. Setzen Sie niemals `CARGO_TARGET_DIR` (das macht den Cache über Worktrees hinweg unbrauchbar und vermischt Crates zwischen gleichzeitigen Builds). Wenn Builds hängen, ist möglicherweise ein sccache-Server blockiert: `sccache --stop-server` und erneut bauen.
- **Ein Gate pro Checkout.** Führen Sie in einem Checkout weder einen Pull noch einen Branch-Wechsel aus, während dort ein Gate läuft; geben Sie jedem gleichzeitigen Job seinen eigenen Worktree.
- **Lange Befehle.** Builds und Gates dauern Minuten. Führen Sie sie im Hintergrund (oder in einem Subagenten) aus, anstatt die Sitzung zu blockieren.
- **Fehlschläge, die nicht von Ihnen stammen.** Wenn ein aufwendiger Test fehlschlägt, prüfen Sie ihn zuerst auf dem unveränderten `main`: Ein Fehlschlag, der auch auf `main` auftritt, blockiert Ihren PR nicht.
- **Windows.** Das Repository legt LF-Zeilenenden fest (`.gitattributes`). GPU-UI-Tests können auf Laptops mit Hybrid-GPU (zwei Grafikadapter) unzuverlässig sein.
- **macOS.** Das APFS-Standardvolume unterscheidet nicht zwischen Groß- und Kleinschreibung: Tests, die Dateien anlegen, deren Namen sich nur in der Groß-/Kleinschreibung unterscheiden, verhalten sich dort anders.

## Mehr als ein Computer

Agenten lassen sich gut auf mehrere Rechner verteilen, wenn jeder Rechner seinen eigenen kleinen Job-Pool betreibt:

- **Eine Warteschlange pro Rechner.** Eine Textdatei mit Jobs (`work N`, `review N`, `fixup N`) und eine Höchstzahl gleichzeitiger Jobs; eine Schleife startet den nächsten Job, sobald ein Platz frei wird. Eine Koordinator-Sitzung befüllt die Warteschlangen über SSH.
- **Ein Worktree und ein `target/` pro Job.** Gemeinsam genutzte Build-Verzeichnisse beschädigen sich gegenseitig.
- **Doppelte Arbeit vermeiden.** Bevor Sie ein Review oder eine Korrektur in die Warteschlange stellen, prüfen Sie, dass nicht schon ein anderer Rechner eines bzw. eine für denselben PR und Commit ausführt. Zwei Reviewer in einem Worktree überschreiben sich gegenseitig.
- **Den Job passend zum Rechner wählen.** Große PRs (Gates mit 1,000+ (tausend und mehr) Testschritten) gehören auf die schnellsten Rechner; kleine Reviews laufen überall.
- **Die Abonnements einteilen.** Geben Sie jedem KI-Tarif ein Wochenbudget und verteilen Sie es über die Woche, damit ein arbeitsreicher Tag es nicht aufbraucht; geben Sie günstige Arbeit (Triage, Durchsichten der Issues, Recherche) an billigere Modelle.

## Subagenten verwenden

- Lassen Sie **Subagenten** Gates, Reviews und Recherchen ausführen, während die Hauptsitzung weiter plant; ihre Ergebnisse kommen als kurze Zusammenfassung zurück.
- **Prüfen Sie Ihre eigene Änderung nie** mit dem Agenten, der sie geschrieben hat – ein unabhängiger Reviewer findet, was der Kontext des Autors verdeckt.
- Verwenden Sie das **stärkere Modell für sicherheitsrelevante Arbeit** (Werkzeugbahnen, Postprozessoren, Simulation, Geometrie) und günstigere Modelle für formale Prüfungen und die Triage.
- Halten Sie die Aufträge an Subagenten konkret: die Nummer des Issues oder PR, was zu prüfen ist und was nicht angerührt werden darf.

## Kein Programmierer? Möglichkeiten, ohne Agenten zu helfen

### Die Issues sind das Backlog

Jede Arbeit an CamCraft ist ein offenes [GitHub-Issue](https://github.com/NeoTech/Camcraft/issues): Fehler, Features, Recherche, Dokumentation. Es gibt keine separate Roadmap. Das bedeutet, dass Hilfe in der Issue-Liste ankommt, auch ohne Code zu schreiben:

- **Lesen und kommentieren.** „Ich sehe das auch, auf <machine>, in Version X“ oder ein Modell, das das Problem zeigt, macht ein Issue leichter zu beheben und rückt es nach oben.
- **Gute Issues anlegen.** Verwenden Sie die Vorlagen (Fehler, Werkzeugbahn, UI/UX, Feature). Ein guter Fehlerbericht enthält: was Sie getan haben, was passiert ist, was Sie erwartet haben, die CamCraft-Version, Ihre Maschine und Steuerung sowie die Projektdatei (`.cc`) oder das Modell, falls Sie es weitergeben können. Ein Problem pro Issue.
- **Korrekturen prüfen.** Wenn in einem Issue „fixed in PR #N“ (in PR #N behoben) steht, ist es eine echte Hilfe, die Korrektur auf Ihrer Maschine auszuprobieren und das Ergebnis zu kommentieren.

### Mit Konstruktionen beitragen

Testteile sind wertvoll: Echte Formen finden echte Fehler. Wenn Sie Bauteile konstruieren (in SolidCraft oder einem beliebigen CAD):

- Geben Sie **eigene** Modelle oder solche, deren Lizenz dies erlaubt, zusammen mit dem Issue weiter, in dem sie ein Problem zeigen (hängen Sie eine STEP-Datei an oder das `.cc`-Projekt mit dem Modell).
- Am besten ist ein Bauteil, das „einfach sein sollte, das CamCraft aber ablehnt oder bei dem die Schnitte falsch sind“. Geben Sie an, was Ihrer Erwartung nach passieren sollte.
- Laden Sie keine CAD-Daten von Herstellern und keine heruntergeladenen Modelle hoch, deren Lizenz die Weitergabe verbietet; beschreiben Sie stattdessen die Form.

## Ich habe eine CNC-Maschine – wie bringe ich sie in CamCraft zum Laufen?

1. **Prüfen Sie, was vorhanden ist.** CamCraft liefert Maschinendateien in [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) und Postprozessoren (G-Code-Dialekte) in [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts) mit: Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak und weitere. Wenn der Dialekt Ihrer Steuerung dabei ist, wählen Sie eine ähnliche Maschinendatei und stellen Sie Ihre Verfahrwege ein – Sie können noch heute loslegen.
2. **Wenn Ihre CNC-Maschine fehlt**, eröffnen Sie ein Issue (oder fragen Sie auf Discord) mit dem Titel `Machine: <make model>` und folgenden Angaben:
   - die Steuerung und ihre Version (zum Beispiel „Mach3“, „LinuxCNC 2.9“, „Fanuc 0i-MF“);
   - Verfahrweg in X, Y und Z sowie Zoll oder mm;
   - Drehzahlbereich der Spindel, Werkzeugwechsler oder manueller Wechsel, Kühlschmierstoff, Messtaster;
   - welche Werkstücknullpunkte Sie verwenden (G54...);
   - ein kurzes Programm, das die Steuerung nachweislich akzeptiert und das Sie von Hand geschrieben oder aus dem Handbuch der Steuerung übernommen haben.
3. **Der erste Schnitt ist ein Luftschnitt.** Lassen Sie jedes neue Programm oberhalb des Bauteils (oder im Simulator der Steuerung) laufen, bevor Sie in Metall oder Holz schneiden, und berichten Sie, was die Steuerung getan hat – Alarme, die Zeile, in der sie angehalten hat, alles Unerwartete.

## Clean Room: was wir verwenden können und was nicht

CamCraft ist ein Clean-Room-Projekt: Es wird ausschließlich aus öffentlichen Normen, Handbüchern von Steuerungen und Maschinen, allgemeinem Zerspanungswissen und unseren eigenen Tests aufgebaut – niemals aus dem Code oder der Ausgabe eines anderen CAM-Produkts. So bleibt das Projekt frei nutzbar und darf frei weitergegeben werden. In der Praxis:

- **Willkommen:** Ihre eigenen Modelle und Projektdateien; von Hand geschriebene Programme; Handbücher von Steuerungen und Maschinen; öffentliche G-Code-Referenzen (RS-274, ISO 6983); Messungen und Fotos von Ihrer eigenen Maschine.
- **Bitte senden Sie nicht:** G-Code oder Postprozessoren, die ein anderes CAM-Programm erzeugt hat (zum Beispiel Fusion 360 oder HSMWorks), deren Werkzeugbibliotheken, Screenshots ihrer Dialoge oder aus ihrer Hilfe kopierten Text. Selbst als Beispiel nach dem Motto „so sollte es aussehen“ dürfen wir es nicht lesen. Beschreiben Sie stattdessen das gewünschte Verhalten in eigenen Worten.

## Ihr Agent hilft bei mehr als nur Code

Fragen Sie ihn in einfachen Worten, wann immer etwas im Weg steht:

- **Einen Schritt erklären.** „Was verlangt dieser Review-Kommentar von mir?“, „Was bedeutet diese Fehlermeldung?“, „Gehe dieses Issue Schritt für Schritt mit mir durch.“
- **Screenshots.** Er kann einen Screenshot auf den Teil zuschneiden, auf den es ankommt, oder ein CamCraft-Panel über das UI-Test-Harness headless rendern – praktisch für die Vorher-nachher-Bilder, die eine UI-Änderung braucht.
- **Ausformulieren.** Aus dem, was Sie gesehen haben, einen klaren Fehlerbericht, eine PR-Beschreibung oder einen Kommentar machen, mit den Details, auf die Reviewer achten.
- **Das Handbuch für Sie lesen.** Den Teil im Handbuch Ihrer Steuerung finden, auf den es ankommt, oder ein kurzes G-Code-Programm Zeile für Zeile prüfen.
- **Vor dem Absenden prüfen.** „Enthält der Text meines PR alles, was die Reviewer sehen wollen?“

## Wenn etwas unklar ist

1. Fragen Sie zuerst Ihren Agenten – er hat die Projektregeln gelesen.
2. Fragen Sie auf dem [CamCraft Discord](https://discord.gg/bBWjkAgX5). Keine Frage ist zu klein.
3. Wenn diese Seite oder die Anleitung unklar ist, ist das ein Fehler: Melden Sie es auf Discord oder eröffnen Sie ein Issue. Wir verbessern lieber die Dokumentation, als einen Helfer zu verlieren.

## Wir alle arbeiten ehrenamtlich

Alle hier bringen ihre eigene Zeit ein, und jeder Beitrag hilft: ein Kommentar, ein Test auf Ihrer Maschine, die Korrektur eines Tippfehlers, ein Modell, das einen Fehler zeigt, ein PR. Haben Sie Geduld – ein Review kann einige Stunden oder einen Tag dauern. Seien Sie freundlich – gehen Sie von guter Absicht aus, bedanken Sie sich und beziehen Sie Feedback auf die Arbeit, nicht auf die Person. Neue Helfer sind immer willkommen.

## FAQ

**Ich kann kein Rust. Kann ich trotzdem helfen?** Ja. Der Agent schreibt den Rust-Code; Sie lenken ihn, lesen, was er nach eigenen Angaben getan hat, und prüfen, ob das Ergebnis das leistet, was das Issue verlangt. Viel Hilfe braucht überhaupt keinen Code: einen Build auf Ihrer echten Maschine und Steuerung testen, ein Modell und den fehlerhaften G-Code senden, einen Postprozessor anhand des Handbuchs Ihrer Steuerung prüfen, ein Release ausprobieren und sagen, was Sie verwirrt hat, oder die Anleitung verbessern.

**AGENTS.md ist lang. Muss ich das lesen?** Nein – Ihr Agent liest es. Beginnen Sie oben mit „Ihre erste Stunde“. Wenn in einem Review etwas verlangt wird, steht im Kommentar, was und warum.

**Ich habe Angst, etwas kaputt zu machen.** Sie können `main` nicht kaputt machen: Jede Änderung durchläuft einen PR, ein Review und die Tests, und ohne das gelangt nichts auf eine Maschine. Ein Draft-PR, aus dem nichts wird, kostet nichts; schließen Sie ihn und versuchen Sie ein anderes Issue.

**Mein Agent ist in die falsche Richtung gelaufen.** Halten Sie ihn an, sehen Sie sich an, was er geändert hat (`git diff`), und lenken Sie ihn entweder zurück oder beginnen Sie auf einem frischen Branch von vorn. Halten Sie Issues klein: ein Fehler, ein PR.

**Wie viel kostet es, und wie viel Zeit braucht es?** Eine kleine Korrektur ist meist eine Agentensitzung und ein bis zwei Stunden Ihrer Aufmerksamkeit, über einen Tag verteilt (das Review läuft, während Sie anderes tun). Wählen Sie anfangs Issues mit `effort:low` oder `effort:medium`; sie verbrauchen am wenigsten von Ihrem KI-Tarif.

**Mein Computer ist klein oder langsam.** Bearbeiten Sie jeweils nur ein Issue in einem Worktree, installieren Sie sccache und entfernen Sie Worktrees, nachdem ihre PRs gemergt sind. Testen und Berichten helfen genauso viel wie Code.

**Ich habe eine CNC-Maschine, aber keine Entwicklungsumgebung.** Besitzer von CNC-Maschinen gehören zu den nützlichsten Helfern: Echte Steuerungen finden, was Tests nicht finden können. Siehe oben „Ich habe eine CNC-Maschine“, und sagen Sie auf Discord, was Sie haben; wir senden kleine Programme zum Prüfen (immer zuerst als Luftschnitt oder Dry Run).

**Ich bin überfordert. Wo fange ich überhaupt an?** Sagen Sie auf Discord Hallo und erzählen Sie uns, was Sie haben und was Ihnen Spaß macht. Jemand wird Sie auf eine kleine Sache hinweisen. Jeder, der hier beiträgt, hat mit einem kleinen Issue angefangen.

## Wo wir uns austauschen

- [CamCraft Discord](https://discord.gg/bBWjkAgX5) – Fragen, Testmaschinen, Koordination.
- [craftydevs.org](https://www.craftydevs.org/) – CamCraft und SolidCraft, das Open-Source-Paar aus CAM und CAD, mit Links zur Website, zu GitHub und zum Status-Dashboard jedes Projekts.

Dank an den Contributor-Leitfaden von SolidCraft, dessen Ideen „zuerst ansehen, was offen ist“, „in wenigen Minuten lauffähig“ und „erster PR einer Serie“ wir hier in angepasster Form übernommen haben (Apache-2.0).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
