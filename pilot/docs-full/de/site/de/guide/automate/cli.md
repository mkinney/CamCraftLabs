+++
title = "Befehlszeile"
description = "Projekte und Skripte ohne Fenster verarbeiten oder MCP-Aufrufe an ein laufendes Fenster senden."
weight = 1
aliases = ["guide/cli/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

`camcraft-cli` läuft normalerweise headless: dieselben Befehle und dieselbe Prüfschranke des Postprozessors wie im Fenster, ohne Benutzeroberfläche. Mit `--ui` steuert es stattdessen ein vorhandenes Fenster. Erstellen Sie es wie unter [Installation](@/guide/getting-started/install.md) gezeigt (ein Debug-Build ist `target/debug/camcraft-cli`; ein Release-Build ist `target/release/camcraft-cli`). Die Beispiele für die Headless-Ausgabe unten wurden mit dem Build 0.18.0 aus diesem Repository vom Stammverzeichnis des Repositorys aus ausgeführt, und die Ausgabe ist an den angegebenen Stellen gekürzt. Protokollzeilen (mit Zeitstempeln) sind auf ihre Meldung gekürzt.

<a id="open-a-file-in-the-window"></a>

## Eine Datei im Fenster öffnen

Verwenden Sie die Desktop-Programmdatei `camcraft-ui`, um eine Datei von der Befehlszeile aus zu öffnen. Dies startet ein neues Fenster; es ist unabhängig von der unten beschriebenen Verbindung mit `--ui` zu einem vorhandenen Fenster.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Das Fenster akzeptiert `.stl`, `.obj`, `.step`, `.stp`, native Solidcraft-Konstruktionen `.sc` und `.solidcraft` sowie Projekte (`.cc` oder eine ältere `.camproj`-Datei). Ein Modell durchläuft den normalen Importbefehl; ein Projekt durchläuft den normalen Öffnen-Befehl. Der Wert einer Option wird nicht als Dateipfad behandelt.

Mehr als eine Datei, eine unbekannte Dateiendung oder ein Pfad, der keine Datei ist, wird abgelehnt, und eine Meldung (`open refused: ...`) nennt das Abgelehnte beim Namen. Das Fenster startet trotzdem mit einem leeren Projekt. Dabei werden keine Dateien an ein bereits laufendes Fenster weitergeleitet. Unter macOS funktioniert es, den Pfad an die Programmdatei zu übergeben; Dateiereignisse von `open -a` werden von diesem Weg über Startargumente nicht unterstützt.

`camcraft-ui --read-only job.cc` öffnet das Projekt schreibgeschützt. Verwenden Sie dies für ein mitgeliefertes Beispiel, einen freigegebenen Job oder eine Referenzkopie in einem freigegebenen Ordner. Sie können Änderungen vornehmen. Save überschreibt die geöffnete Datei nicht, sondern öffnet Save As. Wählen Sie einen anderen Pfad, um Ihre eigene Kopie zu schreiben und sie weiter zu bearbeiten. Die Auswahl der geöffneten Datei in Save As wird abgelehnt. In der Titelleiste steht **(read-only)**, bis Sie in eine andere Datei speichern. Eine Modelldatei wird wie gewohnt importiert, weil ein Import ein neues Projekt anlegt. Ein Agent erhält dasselbe Ergebnis mit dem MCP-Werkzeug `open_project` und `read_only: true`.

## Ein laufendes Fenster steuern

Starten Sie zuerst CamCraft. Der `--ui`-Modus sendet dieselben [MCP-Werkzeuge](@/guide/automate/mcp.md) an dieses Fenster. Jeder Aufruf läuft auf dem eigenen Dokument und dem eigenen Rückgängig-Verlauf des Fensters: Änderungen erscheinen dort, und **Ctrl+Z** macht sie rückgängig. Er weicht nie auf ein separates Dokument ohne Oberfläche aus.

Verwenden Sie diese Befehlsformen (keine aufgezeichnete Ausgabe):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` listet Prozess-IDs, Versionen und die Pfade der geöffneten Projekte aus den Erkennungsdateien auf. Ein abgestürztes Fenster kann eine veraltete Datei hinterlassen. Bei mehreren Fenstern wählen Sie eines mit `--window` und seiner Prozess-ID oder dem Pfad des geöffneten Projekts aus. `call` erwartet den Namen eines MCP-Werkzeugs und optional ein JSON-Objekt. Der Befehl gibt die Antwort des Werkzeugs aus. `mcp` verbindet die stdio-MCP-Sitzung eines Agenten mit dem Fenster; es wird kein weiteres Dokument gestartet. `script` und `process` akzeptieren `--ui` nicht.

- Kein laufendes Fenster (oder nur veraltete oder nicht bestätigte Verbindungsdateien): Exit-Code 3, nichts wurde ausgeführt.
- Mehrere Fenster ohne Auswahl oder ungültige Argumente: Exit-Code 2.
- Ein abgelehnter Werkzeugaufruf: Exit-Code 1.
- Ein Fenster, das mit einem anderen Befehl beschäftigt ist: Exit-Code 4. Die Verbindung bedient jeweils nur einen Client. Solange ein aktiver Befehl (etwa ein langes `generate`) oder eine offene `--ui mcp`-Sitzung die Verbindung belegt, wartet eine zweite `call`- oder `mcp`-Verbindung bis zu 5 Sekunden auf den Handshake, gibt `is busy with another call (nothing ran)` mit der Prozess-ID und dem Projekt des Fensters (oder `an unsaved document`) aus und beendet sich mit 4. Warten Sie, bis der aktive Aufruf abgeschlossen ist, und versuchen Sie es erneut, statt das Fenster neu zu starten oder Verbindungsdateien zu löschen.
- Ein erfolgreicher Aufruf: Exit-Code 0.

Die Erkennung verwendet den lokalen Verbindungsordner des aktuellen Benutzers. Geben Sie dessen Dateien nicht weiter: Sie enthalten das Verbindungstoken. `CAMCRAFT_UI_LINK_DIR` legt stattdessen einen anderen Ordner fest. Ein Fenster, das mit `CAMCRAFT_UI_LINK=off` gestartet wurde, hat keine Verbindung.

## Hilfe und Version

Verwenden Sie `camcraft-cli help` für die Befehlsliste, oder hängen Sie `--help` an einen Befehl an, um seine Optionen zu lesen, ohne ihn auszuführen. `camcraft-cli --ui --help` beschreibt den Live-Fenster-Modus. Die ältere Aufzeichnung ohne Oberfläche unten zeigt den Hilfebildschirm der Version 0.18.0, nicht die vollständige aktuelle Befehlsliste.

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## Ein Projekt generieren und mit dem Postprozessor ausgeben

`process` lädt ein Projekt (`.cc` oder ein älteres `.camproj`), generiert dessen Werkzeugbahnen, führt dieselben Prüfungen wie Post aus und schreibt mit `-o` das NC-Programm. Mit `-o` überschreibt `--post-option <key=value>` eine Option des Postprozessorskripts; für weitere Optionen wiederholen Sie die Angabe.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

Ohne `-o` wird nur generiert und verifiziert, ohne etwas zu schreiben (auch hier Exit-Code 0).

Wählen Sie den Postprozessor mit `--cps`: ein integrierter Name (Groß- und Kleinschreibung beachten, wie in der Fehlermeldung unten aufgelistet) oder der Pfad einer `.cps`-Datei.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## Einen Sim-Job exportieren

Ein Sim-Job ist das, was eine Simulation für eine Aufspannung benötigt: das Bauteil, das Rohteil, die Spannmittel, die Werkzeuge und die geplante Werkzeugbahn jedes Arbeitsgangs. Er ist ein `camcraft.sim-bundle.v1`-Verzeichnis.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` benennt die Aufspannung und ist erforderlich, wenn das Projekt mehr als eine hat. Das Verzeichnis muss neu oder leer sein. Die Werkzeugbahnen müssen generiert und aktuell sein: `sim-job` generiert nicht. Exit-Code: 0 geschrieben, 1 abgelehnt, 2 Aufruffehler.

| Datei | Inhalt |
|---|---|
| `setup.json` | das Manifest, der Ursprung des Werkstückversatzes und, bei einem Quader oder Zylinder, das analytische Rohteil |
| `tools.json` | die Werkzeuge der Arbeitsgänge: Art, Fräser, Schaft und Werkzeughalter sowie der eingeschlossene Spitzenwinkel eines Bohrers (`tip_angle_deg`) |
| `part.stl` | das Bauteil, so gedreht, wie die Aufspannung es hält |
| `stock.stl` | das Rohteil, wenn es weder ein an den Achsen ausgerichteter Quader noch ein aufrecht stehender Zylinder ist |
| `workholding/NN.stl` | die Spannvorrichtungen der Aufspannung und der Maschinentisch |
| `plan/NN.cl` | die Werkzeugbahn des Fräsermittelpunkts für jeden Arbeitsgang, in der Reihenfolge des Programms |

Alle Längen sind in Millimetern im Koordinatensystem der Aufspannung angegeben, einschließlich der Z-Höhen des Plans. Eine Programmkoordinate ist eine Koordinate der Aufspannung minus dem Ursprung des Werkstückversatzes.

`sim-job` schreibt nichts und nennt den Grund, wenn der Job die Wahrheit nicht wiedergeben kann: eine veraltete oder fehlende Werkzeugbahn, kein Rohteil oder Bauteil, ein von einer früheren Aufspannung hinterlassenes Rohteil, ein anderes Werkzeug als ein Schaft-, Kugel- oder Torusfräser oder ein spitzer Bohrer (ein NC-Anbohrer, ein Flachbohrer, ein Gewindebohrer und die anderen Bohrungswerkzeuge werden abgelehnt), ein Arbeitsgang zum Drehen, für Blech, mit Draht, angestellt oder mit Rundtisch oder anderer Rundachse, ein vom Postprozessor ausgegebenes Muster oder ein gedrehter oder umgeklappter Werkstückversatz. Ein Job gibt Geometrie und Werkzeugbahnen an. Er ist kein Beweis dafür, dass das Programm frei von Kollisionen ist.

<a id="run-a-script"></a>

## Ein Skript ausführen

`script` führt einen JavaScript-Job (eine `.js`- oder `.camscript`-Datei) über die `cam`-Befehle aus (Typdefinitionen in `assets/scripts/cam.d.ts`; ein lauffähiges Beispiel ist `assets/scripts/example-batch.js`). Jede Änderung an den Daten läuft über dieselben rückgängig machbaren Befehle wie im Fenster. `cam.log` schreibt in das Protokoll, und die Antwort des letzten Befehls im Skript wird als JSON auf stdout ausgegeben.

Ein Modell und eine Werkzeugbibliothek importieren (`scratch/import.js`):

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(`cam.log` gibt jedes Argument in einer eigenen Zeile aus.) `importTools` erwartet den Modus `"add"`, `"update"` oder `"replace"`, optional `holders`, optional `format` (`"auto"`, `"camtools"`, `"pathpilot"` oder `"hurco"`) und optional `units` (`"mm"` oder `"inch"`). `exportTools` akzeptiert ebenfalls optional `format` und `units` (oder erkennt PathPilot-`.csv` und Hurco-`.TCM` an der Dateiendung des Pfads). Ein Hurco-`.TCM`-Export lehnt ein Werkzeug ab, dessen Werkzeughalter keine Werkzeuglänge angibt (exportieren Sie ein solches Werkzeug nach `.camtools`). Lesen Sie [Werkzeuge und Werkzeugbibliotheken](@/guide/set-up/tools.md), bevor Sie eine Bibliothek ersetzen. Diese Seite erläutert die unterstützten Formate, die Werkzeugnummern und die Gründe für eine Ablehnung beim Import. Exportieren Sie vor dem Ersetzen eine Kopie, wenn Sie die aktuelle Bibliothek behalten müssen.

Ein Projekt generieren und mit dem Postprozessor ausgeben (`scratch/job.js`):

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

`cam.save()` ohne Pfad überschreibt die Datei, die `cam.load` geöffnet hat. Der Aufruf lehnt das Speichern ab und nennt die Datei, wenn diese Datei auf dem Datenträger nach dem Laden oder dem letzten Speichern geändert wurde. Zum Beispiel wurde sie von einem zweiten CamCraft-Fenster, einem `git pull` oder einer anderen Person aus dem Team in einem freigegebenen Ordner geschrieben. Speichern Sie unter einem anderen Pfad, oder ersetzen Sie die Datei mit `cam.save(null, { overwrite: true })`.

## Exit-Codes

| Code | Bedeutung | Beobachtet |
|---|---|---|
| 0 | erfolgreich: Der Lauf wurde abgeschlossen und bei `process` wurde die Verifizierung bestanden | alle Läufe oben |
| 1 | abgelehnt oder fehlgeschlagen: eine abgelehnte Postprozessor-Ausgabe, eine fehlende Datei, ein unbekannter Postprozessorname, ein Skriptfehler | unten |
| 2 | Aufruffehler: kein oder ein unbekannter Befehl, ein fehlendes Argument, eine nicht lesbare Skriptdatei oder `--ui` bei mehreren Fenstern ohne `--window` | unten |
| 3 | nur `--ui`: Kein laufendes Fenster hat geantwortet (oder die Verbindungsdateien sind veraltet oder nicht bestätigt); nichts wurde ausgeführt | Live-Fenster-Modus |
| 4 | nur `--ui`: Das Fenster ist mit einem anderen Aufruf beschäftigt; nichts wurde ausgeführt | Live-Fenster-Modus |

Ablehnungen werden auf stderr ausgegeben, und ein abgelehnter Postprozessorlauf schreibt keine Datei. Wenn die Programmschranke oder eine Warnung die Ausgabe des Postprozessors ablehnt, erhält stdout zusätzlich eine JSON-Zeile: `reason` (der Text auf stderr) und `findings`. Jeder Befund hat `op`, `move`, `kind`, `message` und `blocks_post`, so wie sie das Werkzeug `verify` liefert; ein Problem der Schranke hat zusätzlich `gate_kind`. `kind` ist `null` bei einem Text des Postprozessorskripts. Eine Ablehnung, die nur aus einem Text besteht, wie die nachstehenden, gibt kein JSON aus.

Mit `-o` enthält die JSON-Antwort von `process` das Feld `post_findings`: die Warnungen der geschriebenen Postprozessorausgabe, die nichts sperren. In einem Job-Skript gibt `cam.post` sie als `findings` zurück, und der Fehler eines abgelehnten `cam.post` hat ebenfalls `findings`.

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

Die obige Zeile zum Argument von `script` zeigt den aktuellen Text.

Prüfen Sie in einem Shell-Skript den Code, nicht den Text: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Den Agent-Skill installieren

`camcraft-cli --skill <folder|claude|copilot> install` schreibt einen Skill für KI-Agenten, der diese Befehlszeile vermittelt: die Modi, die Exit-Codes, Beispiele und den vollständigen Hilfetext. `folder` schreibt `SKILL.md` in den Ordner, den `--dir` angibt; `claude` schreibt `.claude/skills/camcraft-cli/SKILL.md` in den aktuellen Ordner oder mit `--user` in den Benutzerordner; `copilot` schreibt eine `.github/instructions/camcraft-cli.instructions.md`-Datei. `--force` ersetzt eine bereits vorhandene Skill-Datei.

Die Installation verweigert einen symbolischen Link an dem von Ihnen angegebenen Ordner oder irgendwo darunter, auch einen ins Leere zeigenden Link und eine Windows-Junction, selbst mit `--force`. Die Diagnosemeldung gibt den Pfad des Links an. Ein symbolischer Link oberhalb des angegebenen Ordners ist zulässig, etwa `/tmp` unter macOS. `--force` ersetzt weiterhin eine reguläre Datei.

## Ein ausgegebenes Programm mit camcraft-sim prüfen

`camcraft-sim` ist ein eigenständiges Programm. `camcraft-sim check` liest eine vom Postprozessor ausgegebene G-Code-Datei wieder ein und beurteilt sie anhand des Rohteils, der Werkzeuge, der Maschinendatei und der Spannvorrichtungen, ohne ein Fenster. Der Exit-Code ist 0, wenn jede Prüfung ausgeführt und bestanden wurde (dafür ist `--start` erforderlich), 1 bei fehlerhafter Eingabe, 2, wenn eine Prüfung fehlgeschlagen ist (jeder Befund nennt seine NC-Zeile), und 3, wenn eine Prüfung nicht beurteilt wurde.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` und jedes `--fixture` erwarten einen Quader `x0,y0,z0,x1,y1,z1` in mm, im Koordinatensystem des ersten Werkstückversatzes des Programms. `--tools` ordnet jeder Werkzeugnummer ihren Durchmesser in mm zu, mit optionalen Wörtern: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` und `holder=<diameter>x<length>`, zum Beispiel `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Die Hauptspindelprüfung beanstandet jede Vorschub-, Bogen- oder Bearbeitungszyklusbewegung, die Rohteil schneidet, während die Hauptspindel steht (kein `M3` oder `M4` seit dem Start, seit einem `M5` oder seit einem Werkzeugwechsel); mit `--dialect haas` startet ein `G84`-Gewindebohrzyklus mit einer Drehzahl über null die Hauptspindel selbst, sodass seine Bewegungen die Hauptspindel drehen, und nach dem Zyklus steht die Hauptspindel wieder (ein `G84` ohne `S`-Wort oder mit `S0` sowie ein `G74` gelten weiterhin als Schnitte bei stehender Hauptspindel); `probe` kennzeichnet einen Messtaster, der kein Rohteilmaterial abträgt, und nimmt dieses Werkzeug von der Prüfung aus. Eine Bewegung bei stehender Hauptspindel, die innerhalb von etwa zwei Rohteilzellen Abstand zum Material verläuft, ohne einen Schnitt, den das Rohteilraster darstellen kann, wird als nicht beurteilt gemeldet. `--wcs G54=x,y,z` gibt die Maschinenposition eines Werkstückversatzes an, eine Angabe für jeden Versatz von G54 bis G59. Eine Prüfung, die die Maschinenposition eines Versatzes benötigt, die kein `--wcs` angibt, wird als nicht beurteilt gemeldet. Die Position ist der Ort der Hauptspindelnase, wenn sie am Nullpunkt des Versatzes steht: Die Prüfung addiert die ganze Länge jedes Werkzeugs (Spannut, Schaft und Werkzeughalter). Ein Werkzeug ohne `flute=` oder ohne `holder=` wird beim Maschinenmodell als nicht beurteilt gemeldet, und beim Z-Endanschlag dann, wenn seine Spitze nicht über den oberen Endanschlag hinausragt. Bei einer Maschinendatei ohne URDF-Modell wird jede Zeile, in der G28, G30 oder G53 ein Z angibt, als nicht beurteilt gemeldet: Die Datei gibt den Endanschlag des Z-Schlittens nicht an. `--cell <mm>` legt die Zelle des Rohteilrasters fest; ohne diese Angabe ergibt sich die Zelle aus dem kleinsten Werkzeug. `--passive-m 10,11` (oder `M10,M11`) benennt M-Codes der Maschine, die keine Achse bewegen, etwa für eine Klemmung oder eine Tür: Jeder davon bleibt erhalten und bewegt nichts. Ein Code, den der Reader bereits kennt (M0 bis M9, M30, M88, M89), sowie M98 oder M99 werden abgelehnt.

**Senkrechtes Eintauchen.** Die Prüfung `entry` liest jede gerade Vorschubbewegung nach unten in das Rohteil. Sie schlägt mit Angabe der NC-Zeile fehl, wenn das Werkzeug in seiner Mitte keine Schneide hat oder wenn die Bohrung tiefer ist, als die Spannut lang ist. Geben Sie das Werkzeug mit `center-cut` oder `no-center-cut` und mit `flute=` in `--tools` an, zum Beispiel `T1=10:flute=20:no-center-cut`; ein `ball`-Werkzeug braucht kein Wort. Ein Eintauchen mit einem Werkzeug, das diese Angaben nicht macht, wird als nicht beurteilt gemeldet. Dasselbe gilt für ein Eintauchen an einer dünnen Bodenfläche, einem Rand oder einer Wand, die das Rohteilraster nicht von Luft unterscheiden kann, wenn das Werkzeug es nicht ausführen könnte; ein kleineres `--cell` liest genauer. Ein Eintauchen bei indexierter A-Achse oder nach einem Schnitt bei einer solchen wird ebenfalls nicht beurteilt.

Eine Vorschubbewegung nach unten, die nicht senkrecht ist, wird nur in einem Fall gelesen: Sie ist steiler als 30 Grad gegenüber der Waagerechten, und ihr Werkzeug gibt `no-center-cut` oder keines der beiden Wörter an. Für ein solches Werkzeug ist das keine Rampe, und es ist auch kein senkrechtes Eintauchen. Wo die Bewegung in Material führt oder ihm für das Rohteilraster zu nahe kommt, wird sie mit Angabe der NC-Zeile als nicht beurteilt gemeldet. Eine Rampe von wenigen Grad und eine G2- oder G3-Helix werden nicht gelesen, und die PASS-Zeile der Prüfung sagt das.

Die Prüfung muss die Position kennen, von der eine Vorschubbewegung entlang Z ausgeht: X, Y und Z. Sie kennt keine der drei vor der ersten Bewegung ohne `--start` sowie nach einer G28-, G30- oder G53-Bewegung in einem Werkstückversatz ohne `--wcs`. Eine Achse ist nach einer G0- oder G1-Zeile in G90, die sie angibt, wieder bekannt, und die Position ist bekannt, wenn alle drei bekannt sind. Eine Vorschubbewegung entlang Z davor wird mit Angabe der NC-Zeile als nicht beurteilt gemeldet; geben Sie `--wcs` und `--start` an, oder geben Sie X, Y und Z vor dem Eintauchen in Eilgangbewegungen an. Ein Messtaster (`probe`), der mit Vorschub senkrecht in das Material fährt, wird ebenfalls als nicht beurteilt gemeldet und braucht kein Wort `center-cut` oder `flute=`.

### Gegen einen Sim-Job prüfen

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Mit `--job` stammen das Rohteil, die Werkzeuge, die Spannvorrichtungen und der Werkstückversatz aus dem Sim-Job einer Aufspannung, daher werden `--stock`, `--tools` und `--fixture` abgelehnt. `--job` akzeptiert auch das `.cc`- oder `.camproj`-Projekt selbst, mit `--setup`, wenn das Projekt mehrere Aufspannungen hat: Das Programm `camcraft-cli` im selben Ordner wie `camcraft-sim` schreibt den Job in einen temporären Ordner, der wieder entfernt wird.

Die Prüfung lehnt ein Programm ab, das einen anderen Werkstückversatz als den des Jobs verwendet, oder `G10`, `G52` oder `G92`. Was der Job nicht exakt angibt, beurteilt sie nicht und sagt das: ein als Netz angegebenes Rohteil, ein Werkzeug ohne vollständigen Werkzeughalter sowie einen Job ohne Spannvorrichtungen oder mit einer unvollständigen Liste der Spannvorrichtungen (ein Maschinentisch ohne Modell der Spannvorrichtung ist eine solche Liste). Eine Spannvorrichtung, deren Netz nicht geschlossen ist, wird als ihr Begrenzungsquader beurteilt.

Ein Bohrer führt den Schnitt mit seinem Spitzenkegel aus, bei jedem Tieflochbohren-Schritt seines Bearbeitungszyklus. Ein Eilgang senkrecht nach oben liest den Bohrer mit diesem Kegel, daher ist das Herausfahren aus einer Bohrung frei. Jeder andere Eilgang liest den vollen Durchmesser des Bohrers bis hinab zu seiner Spitze und kann daher Material melden, das die Spitze verfehlen würde, zum Beispiel ein Eilgang zurück nach unten in eine gebohrte Bohrung. Eine stehende Hauptspindel, die eine gebohrte Bohrung nur berührt, wird nicht beurteilt. Ein Werkzeug ohne angegebene Art in `tools.json` wird als Schaft-, Kugel- oder Torusfräser beurteilt, und ein Hinweis nennt es.

Die Prüfung `entry` läuft auch bei einem Job. Ein Bohrer des Jobs führt den Schnitt in seiner Mitte aus. Für ein Werkzeug einer anderen Art gibt der Job das nicht an, daher wird dessen senkrechtes Eintauchen in Material als nicht beurteilt gemeldet.

Ein bestandenes Ergebnis sagt **nicht**, dass das Programm mit den geplanten Werkzeugbahnen des Jobs übereinstimmt oder dass es das Bauteil verschont: Keines von beiden wird verglichen.

Die ältere Rohteilsimulation einer CLFile ohne Oberfläche ist jetzt `camcraft-sim cl`. `camcraft-sim cl --help` und `camcraft-sim check --help` geben die jeweiligen Optionen aus.

**Dialekte.** `--dialect` ist einer der Werte `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` oder `carvera`, oder `--post` übernimmt ihn aus einem Postprozessor. Diese Leseregeln sind hinzugekommen:

- Ein `P` bei `G84` ist die Verweilzeit am Grund der Gewindebohrung im FANUC-Dialekt (in den Millisekunden seiner P-Einheit für Bearbeitungszyklen), im Tormach-Dialekt und im LinuxCNC-Dialekt (in Sekunden). Die Verweilzeit bleibt wie die Verweilzeit der anderen Bearbeitungszyklen über die Bohrungsreihe hinweg wirksam, und eine Bewegung mit dem Gewindebohrer ändert sich nicht. Jeder andere Dialekt lehnt `P` bei `G84` weiterhin mit Angabe der Zeile ab. Der Name `linuxcnc` wurde früher dem einfachen `rs274`-Reader zugeordnet. Damit liest der LinuxCNC-Dialekt den Bearbeitungszyklus für den Gewindebohrer, den `linuxcnc.cps` schreibt, und der Tormach-Dialekt liest die Gewindebohrer-Ausgabe von `tormach.cps` wieder ein.
- `G97` wird in den Dialekten LinuxCNC, Tormach und FANUC gelesen, wo `S` in rpm bleibt, und in den anderen abgelehnt, wobei die Meldung den Code nennt. `G92.1` wird in den Dialekten RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG und Carvera gelesen und in den Dialekten FANUC und Haas abgelehnt. Der Reader prüft `G92.1` gegen die anderen Wörter der Gruppe 0 und prüft außerdem einen NC-Satz mit zwei Wörtern für den Arbeitsspindelmodus. `G96`, `G92`, `G92.2` und `G92.3` werden abgelehnt, wobei die Meldung den jeweiligen Code nennt. Bei Carvera bewirken Wörter für Achsen in einem Reset-Satz keine Bewegung, und ein Reset-Satz mit explizitem Bewegungscode wird abgelehnt. Der Vorspann, den der LinuxCNC-Postprozessor schreibt, wird daher vollständig wieder eingelesen.

**Eine A-Achse zum Teilen.** `--indexed-a +X` (oder `-X` für den umgekehrten Drehsinn) gibt an, dass die Maschine eine A-Achse um X durch Y0 Z0 des Werkstücknullpunkts hat, wie es die Arbeitsgänge der 4. Achse von CamCraft tun. Ein A-Wort allein in einem NC-Satz (G0, G1 oder kein Bewegungscode) dreht das Bauteil und bewegt keinen Werkzeugpunkt; G91 addiert zur Teilstellung. Eine neue Teilstellung beginnt einen neuen Programmabschnitt. `--stock` gibt das Rohteil bei A0 an. Die Bewegungen, die bei einer A-Teilstellung ungleich 0 schneiden, werden am Rohteil und nach der Regel für den Werkzeughalter im Bauteilkoordinatensystem bewertet (ein Befund lautet zum Beispiel "part frame, A90" (Bauteilkoordinatensystem)) sowie am Verfahrweg in X, Y und Z bei ihren Programmwörtern. Die Spannvorrichtungen und das Maschinenmodell werden bei diesen Bewegungen nicht bewertet, und ein Programmabschnitt mit Teilstellung, dessen Werkstücknullpunkt in Y oder Z von dem des Rohteils abweicht, wird in der Rohteilprüfung als nicht bewertet genannt. Ein NC-Satz, der ein A-Wort neben X, Y oder Z, einem Wort für einen Kreisbogen, einen Werkzeugwechsel, eine Ebene, die Einheiten oder die Fräserradiuskorrektur enthält, ein Kreisbogen oder ein Bearbeitungszyklus bei einer Teilstellung ungleich 0 oder jedes B- oder C-Wort wird mit Angabe der Zeile abgelehnt.

**Ein URDF-Maschinenmodell.** `--machine <file.mch>` liest die Maschinendatei. Wenn diese Datei `kinematics.default.urdf` angibt, wird das Maschinenmodell aus der URDF-Datei aufgebaut, die aus dem Ordner der `.mch`-Datei gelesen wird, und deren Netze aus dem Ordner der URDF-Datei. Der Loader akzeptiert Links mit Quader, Zylinder, Kugel und STL- oder OBJ-Netz, rechnet Meter in mm und Radiant in Grad um und stellt das Modell anhand der Buchstaben der Achsen in Position. Eine fehlende, nicht lesbare oder ungültige URDF-Datei oder ein solches Netz führt zur Ablehnung mit Exit-Code 1, und es wird nie auf das generierte Modell zurückgegriffen; eine `.mch`-Datei ohne `urdf` behält das generierte Modell. Die Kollisionsprüfung der Maschinenteile wird mit den URDF-Körpern ausgeführt und bewertet jede Bewegung durchgehend über den gesamten Weg, und ein Befund nennt den ersten Berührpunkt. Der Wert `travel` der Maschinendatei bleibt die Grenze für das Programm. Eine Bewegung über einen URDF-Gelenkanschlag hinaus schlägt mit Angabe der Zeile als mechanische Grenze fehl, und nichts wird auf die Grenze gekappt. Eine URDF-Grenze, die von der Maschinendatei abweicht, ergibt einen Hinweis.

## Agentenserver

`camcraft-cli mcp` startet einen Model-Context-Protocol-Server über stdio für einen KI-Agenten; `--connect <host:port>` stellt eine Brücke zu einem laufenden Fenster her, das mit `--mcp-port` gestartet wurde. Die obigen Beispiele decken ihn nicht ab.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
