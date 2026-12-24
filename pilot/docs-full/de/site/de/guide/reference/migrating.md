+++
title = "Umstieg von einem anderen CAM-System"
description = "Was Sie aus Ihrem bisherigen CAM-System in CamCraft übernehmen können, wie Sie es übernehmen und was Sie neu erstellen."
weight = 5
aliases = ["guide/migrating/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

CamCraft liest seine eigenen Formate und neutrale Formate. Es liest weder die Werkzeugbibliotheksdateien noch die Projektdateien oder Postprozessoren anderer CAM-Systeme, und nichts auf dieser Seite verlangt das von ihm. Sie übertragen ein Teil und eine Werkzeugliste in einfachen Formaten, und den Rest erstellen Sie neu. Diese Seite führt Sie durch diesen Weg, zuerst die Werkzeuge.

## Upgrade auf 0.26.0

CamCraft 0.26.0 speichert das Projektformat **78**. Es öffnet unterstützte ältere Projekte und konvertiert sie beim Laden. Ältere Builds, einschließlich 0.25.0, lehnen ein Projekt ab, das mit 0.26.0 gespeichert wurde. Behalten Sie eine ältere Kopie, falls eine andere Person noch einen älteren Build benötigt. Diese Formatänderung umfasst die Bedeutung der Sehnenbreite beim Entgraten, die Reihenfolge, in der Aufspannungen erstellt wurden, und gespeicherte Werkzeugreservierungen.

Erzeugen Sie jeden Arbeitsgang zum Abstechen (**part-off**) neu, bevor Sie ein älteres Projekt über den Postprozessor ausgeben. Die Schnittfuge liegt jetzt vollständig auf der Stangenseite der Abstechebene; eine früher zwischengespeicherte Werkzeugbahn kann nicht über den Postprozessor ausgegeben werden, solange sie nicht neu erzeugt ist.

Spätere Versionen haben das Projektformat erneut geändert. Die Versionshinweise führen jede Änderung auf, und ein älteres CamCraft lehnt ein neueres Projekt ab.

Bei einer **STEP**-Datei ohne Längeneinheit fragt die Desktop-App, ob das Modell in **Millimetern** oder in **Zoll** gezeichnet wurde. Wählen Sie die beabsichtigte Einheit; Cancel importiert nichts. CamCraft geht nicht mehr von Millimetern aus. Importe über MCP und Skripte müssen `units` angeben (`"mm"` oder `"in"`). Die bestehenden Einheitenregeln und die Grenzen für Werkzeughalter und Vorrichtungen finden Sie unter [Einheiten und Koordinaten](@/guide/reference/units-and-coordinates.md#imported-models).

## Werkzeuge

Der Weg ist folgender: Exportieren Sie Ihre Werkzeugliste aus Ihrem bisherigen CAM-System in einer neutralen Form (die meisten Systeme können eine Werkzeugliste als CSV oder Tabellenkalkulation schreiben), ordnen Sie deren Spalten den Werkzeugfeldern von CamCraft zu, schreiben Sie eine CamCraft-Werkzeugbibliotheksdatei und importieren Sie diese.

Eine Werkzeugtabelle von Tormach PathPilot (`.csv`) oder eine Tabelle von Hurco WinMax (`.TCM`) braucht keine solche Datei: CamCraft importiert sie direkt. Siehe [Werkzeugtabellen von Maschinen](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Die Werkzeugbibliotheksdatei

Eine Werkzeugbibliothek ist eine JSON-Datei im CamCraft-eigenen Format `camcraft-tools`, Version 1. Die App schlägt die Erweiterung `.camtools` vor; ein Name mit `.json` funktioniert ebenfalls. Sie sieht so aus:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format` muss genau wie gezeigt lauten. `version` ist bei dieser einfachen Form 1; CamCraft liest die Versionen 1 bis 11 (ein Werkzeug mit angegebenem `max_chip_load` macht die Datei zu Version 11). `units` ist optional und muss, falls vorhanden, `"mm"` sein: Jede Länge in der Datei ist in Millimetern angegeben, unabhängig davon, welche Einheiten die App anzeigt. Rechnen Sie Werkzeugdatenblätter mit Zollmaßen in Millimeter um, bevor Sie die Datei schreiben.
- Jedes Werkzeug braucht einen nicht leeren, eindeutigen `name`. Ein doppelter Name, eine fehlende Definition oder eine Definition, die die Plausibilitätsprüfung von CamCraft nicht besteht, führt zur Ablehnung der gesamten Datei, wobei der betreffende Name genannt wird; nichts wird nur halb importiert.
- Eine bloße Liste von `{name, definition}`-Objekten ohne die umschließende Struktur wird ebenfalls akzeptiert.

Die `definition` eines Werkzeugs enthält diese Felder. Jedes Feld ist erforderlich, sofern es nicht als optional gekennzeichnet ist; verwenden Sie `0`, wo ein Feld für die Werkzeugart nicht gilt:

| Feld | Bedeutung |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, die Arten für das Drehen `turning`, `groove`, `thread` und `form` und weitere; für eine hier nicht aufgeführte Art übernehmen Sie das Wort aus dem Export eines Werkzeugs dieser Art (siehe unten). |
| `diameter` | Schneidendurchmesser, mm. Muss über 0 liegen und darf höchstens 500 betragen. |
| `corner_r` | Eckenradius, mm. `0` bei einem flachen Schaftfräser; höchstens der halbe Durchmesser. |
| `tip_angle` | Eingeschlossener Spitzenwinkel in Grad, wird bei Bohrern gelesen (zum Beispiel `118`). Optional, Standardwert ist `0`. |
| `pitch` | Gewindesteigung in mm pro Umdrehung, wird bei Gewindebohrern gelesen. Optional, Standardwert ist `0`. |
| `flute_len` | Länge der schneidenden Spannuten, mm. |
| `shank_d`, `shank_len` | Schaftdurchmesser und Schaftlänge, mm. |
| `holder_d`, `holder_len` | Durchmesser und Länge des Werkzeughalterzylinders, mm: der einfache Werkzeughalterkörper, den die Kollisionsprüfungen verwenden. |
| `material_group` | Textbezeichnung des Werkstoffs, für den die vorgeschlagenen Schnittwerte gelten. |
| `rpm`, `feed` | Vorgeschlagene Spindeldrehzahl (rpm) und vorgeschlagener Vorschub (mm/min). |

Zu den optionalen Feldern gehören `flutes` (die Anzahl der Schneiden, die der Vorschlag für den Vorschub pro Zahn auswertet) und `number` (die Werkzeugnummer in der Steuerung; ohne sie gibt der Postprozessor ein Werkzeug mit seiner Position in der Liste aus).

Am schnellsten sehen Sie alle Felder für eine benötigte Art, wenn Sie in der App ein solches Werkzeug anlegen, auf der Seite **Tool library** **Export library...** ausführen und die Datei öffnen; der Export ist formatiertes JSON, das Sie lesen und von Hand bearbeiten können.

### Ein Beispiel: von CSV zu `camcraft-tools`

Angenommen, der Export Ihrer Werkzeugliste sieht so aus (Längen in mm; die Spaltennamen sind die, die Ihr System schreibt, Sie ordnen sie nur einmal zu):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Die entsprechende CamCraft-Datei enthält dieselben drei Werkzeuge:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

Beachten Sie, was bei der Umwandlung entschieden werden musste. Aus der Spalte `stick_out` wurde `shank_len`; die Größe des Werkzeughalters steht nicht in der CSV-Datei, daher setzt das Skript einen Standard-Halterzylinder ein (hier 40 mm mal 50 mm), den Sie anschließend durch Ihre tatsächlichen Werkzeughalter ersetzen; `tip_angle` ist der Spitzenwinkel eines Bohrers, den die CSV-Datei nicht enthielt, daher gibt das Skript 118 Grad an. Prüfen Sie jeden dieser Punkte anhand Ihres Werkzeugblatts.

Ein kurzes Skript übernimmt die Umwandlung. Dies ist Python 3, ohne zusätzliche Pakete:

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

Führen Sie es als `python convert.py tools.csv shop.camtools` aus. Wenn Ihr Werkzeugblatt in Zoll vorliegt, multiplizieren Sie im Skript die Längen mit 25.4 und die Vorschübe (Zoll pro Minute) mit 25.4. Prüfen Sie die Ausgabe des Skripts, indem Sie sie importieren: CamCraft lehnt eine Datei ab, die es nicht versteht, und nennt das fehlerhafte Werkzeug und Feld.

### Die Bibliothek importieren

Wählen Sie auf der Seite **Tool library** **Import library...** und wählen Sie die Datei aus. Neben der Schaltfläche legt eine Modusauswahl fest, was mit Namen geschieht, die das Dokument bereits enthält:

- **Add (rename duplicates)**: überschreibt nie. Ein Werkzeug, das mit einem bereits vorhandenen identisch ist, wird übersprungen; ein gleichnamiges Werkzeug, das abweicht, wird unter einem neuen Namen wie `Name (2)` übernommen.
- **Update same-named**: Ein gleichnamiges Werkzeug übernimmt an Ort und Stelle die Definition aus der Datei und behält seine Werkzeugnummer, sodass Arbeitsgänge, die es verwenden, verknüpft bleiben und als veraltet angezeigt werden, bis Sie sie neu erzeugen. Namen, die im Dokument fehlen, werden hinzugefügt.
- **Replace library**: Die Datei wird zum gesamten Werkzeugsatz des Dokuments. Werkzeuge, die in der Datei fehlen, werden entfernt; wenn ein Arbeitsgang eines davon verwendet, wird der gesamte Import abgelehnt und nichts geändert.

Der Import meldet, was er getan hat (hinzugefügt, umbenannt, übersprungen, aktualisiert und bei Replace entfernt), und jeder Import ist ein einzelner Rückgängig-Schritt. Derselbe Import steht in einem Skript als `cam.importTools(path, "add" | "update" | "replace")` zur Verfügung, und `cam.exportTools(path)` schreibt die Werkzeuge des Dokuments wieder als Bibliotheksdatei heraus, was auch eine praktische Sicherung ist. Führen Sie ein Skript mit `camcraft-cli script` aus; die Befehle sind in `assets/scripts/cam.d.ts` aufgeführt.

### Werkzeughalter

Ein Werkzeug beginnt mit dem einfachen Halterzylinder aus `holder_d` und `holder_len`. Ein Werkzeug kann auch ein gezeichnetes Werkzeughalterprofil oder ein platziertes Werkzeughaltermodell mitführen, das im Abschnitt Body des Werkzeugeditors festgelegt wird (**Import body...**). Eine Bibliotheksdatei führt solche Körper unter einem Schlüssel `body` mit und importiert sie standardmäßig (`holders` ist in `cam.importTools` true; geben Sie `false` an, um sie wegzulassen, dann zählt die Zusammenfassung die weggelassenen Werkzeughalter). Für ein Werkzeughaltermodell, das aus der STEP-Datei eines Herstellers importiert wird, gelten dieselben Prüfungen von Einheiten und Platzierung, die in der [Anleitung zu Spannvorrichtungen von Herstellern](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md) beschrieben sind.

### Vor dem Schnitt prüfen

Vergleichen Sie nach dem Import einige Werkzeuge mit Ihrem Werkzeugblatt: Durchmesser, Span-Nutlänge, Auskraglänge und Werkzeugnummer. Am wichtigsten sind die Werkzeugnummern. Ein Werkzeug ohne `number` gibt der Postprozessor mit seiner Position in der Liste aus, und CamCraft verweigert die Ausgabe eines Programms, in dem der Postprozessor für zwei Werkzeuge dieselbe Nummer ausgeben würde.

## Modelle

Laden Sie das Teil mit **File > Model**. STEP ist das bevorzugte Format; STL- und OBJ-Netze werden ebenfalls akzeptiert. Das Modell wird in Millimetern gespeichert. Eine STEP-Datei, die Zoll deklariert, wird in Zoll gelesen und in Millimetern angezeigt. Prüfen Sie daher eine bekannte Bemaßung anhand Ihrer Zeichnung: Wenn sie um den Faktor 25.4 abweicht, korrigieren Sie die Datei, bevor Sie fortfahren.

Ein STEP-Modell wird in ein Dreiecksnetz umgewandelt. Die Grenze für dieses Netz ist das STEP-Facettenbudget, standardmäßig 30 Millionen Dreiecke. Ein für das Budget zu großes Modell wird reduziert importiert, und CamCraft gibt an, wie genau seine Flächen angenähert sind: Prüfungen gegen das Modell sind strenger, und Arbeitsgänge an einem Modell, das zum Prüfen zu grob ist, werden beim Postprozessor-Lauf abgelehnt. Importieren Sie es mit einem größeren Budget erneut, um dies zu beheben: Stellen Sie vor dem Import auf der Modellseite **STEP facet budget (next import)** ein, oder übergeben Sie den Wert aus einem Skript, `cam.import(path, name, facetBudget)`. In beiden Fällen sind Werte von 1 000 bis 60 000 000 zulässig.

## Maschinen und Postprozessoren

Wählen Sie in **Setup** die integrierte Maschine und den Postprozessor, die Ihrer Maschine am nächsten kommen; siehe [Aufspannungen](@/guide/set-up/setups.md) und [Postprozessor-Ausgabe](@/guide/check-and-post/posting.md). CamCraft liefert Maschinendateien (`.mch`) für allgemeine Fräsmaschinen, eine Drehmaschine und eine Dreh-Fräsmaschine (eine Drehmaschine mit angetriebenen Werkzeugen) sowie für mehrere Tormach- und andere Maschinen, außerdem Postprozessoren (`.cps`-Skripte) für Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera und Fanuc Lathe. Für eine Maschine ohne solche Dateien beschreibt der Leitfaden für Mitwirkende [Machine onboarding](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md), was eine Maschinendatei festhält und woher ihre Angaben stammen.

Der Postprozessor Ihres bisherigen Systems wird nicht übernommen, und seine Ausgabe sollte nicht hinüberkopiert werden. Bilden Sie die Maschine anhand des eigenen Handbuchs Ihrer Maschine in einer `.mch`-Datei neu ab und verwenden oder schreiben Sie einen CamCraft-Postprozessor. Aus den Maschinen- oder Postprozessordateien eines anderen Systems wird nichts importiert.

Das erste Programm, das CamCraft mit dem Postprozessor für eine Maschine ausgibt, wird wie bei jedem neuen Postprozessor erprobt: Lesen Sie den G-Code, führen Sie einen Probelauf mit ausgeschalteter Arbeitsspindel und angehobener Z-Achse durch und lassen Sie es im Einzelsatz laufen, bevor es einen Schnitt ausführt. Das Bestehen der Prüfungen von CamCraft ist keine Bescheinigung, dass Ihre Maschine sicher ist.

## Begriffe

Ihr bisheriges System hat dafür eigene Namen; in CamCraft heißen sie:

| Konzept | In CamCraft |
|---|---|
| Eine Spannlage und Ausrichtung des Teils | Eine **Aufspannung**, auf Wunsch mit eigener Maschine und eigenem Postprozessor |
| Das Werkstückkoordinatensystem | Der **Werkstücknullpunkt** der Aufspannung, festgelegt über **Setup > Origin** |
| Das Ausgangsmaterial | **Stock**, das aus einer früheren Aufspannung weitergeführt werden kann |
| Ein Zerspanungsschritt | Eine **operation** in der Liste der Aufspannung |
| Ein Schneidwerkzeug | Ein **tool** in der Werkzeugbibliothek, mit einer Nummer für die Steuerung |
| Der Erzeuger der NC-Datei | Ein **Postprozessor** (`.cps`), ausgeführt mit den `.mch`-Angaben der Maschine |

CamCraft verweigert die Ausgabe durch den Postprozessor, wenn es nicht nachweisen kann, dass ein Programm in Bezug auf die ihm bekannten Angaben zu Modell, Rohteil, Spannvorrichtungen und Maschine sicher ist. Das kann strenger wirken, als Sie es gewohnt sind; siehe [Wenn CamCraft ablehnt](@/guide/reference/refusals.md).

## Was nicht übernommen wird

Vorhandene Werkzeugbahnen und NC-Programme werden nicht importiert. Arbeitsgänge werden in CamCraft aus dem Teil neu erzeugt, und das Programm wird erneut mit dem Postprozessor ausgegeben. Vorschübe, Drehzahlen und alle Parameter der Arbeitsgänge werden neu eingegeben; legen Sie dabei Ihren alten Aufspannplan neben den Bildschirm. Maschinen und Postprozessoren werden wie oben beschrieben neu angelegt.

## Checkliste für den ersten Auftrag

1. Installieren und prüfen Sie die App ([Installation](@/guide/getting-started/install.md), [Erster Start](@/guide/getting-started/first-run.md)).
2. Importieren Sie Ihre Werkzeugliste und vergleichen Sie sie mit Ihrem Werkzeugblatt.
3. Importieren Sie das Teil und prüfen Sie eine Bemaßung, einschließlich ihrer Einheit.
4. Legen Sie Maschine, Postprozessor, Rohteil und Werkstücknullpunkt fest ([Aufspannungen](@/guide/set-up/setups.md)).
5. Fügen Sie Arbeitsgänge hinzu und erzeugen Sie sie; lesen Sie die Diagnosemeldungen.
6. Führen Sie den Postprozessor aus ([Postprozessor-Ausgabe](@/guide/check-and-post/posting.md)). Eine Ablehnung ist ein Ergebnis, kein Fehler: Lesen Sie sie ([Ablehnungen](@/guide/reference/refusals.md)).
7. Lesen Sie den G-Code. Führen Sie einen Probelauf mit ausgeschalteter Arbeitsspindel und angehobener Z-Achse durch und lassen Sie das Programm dann im Einzelsatz an der CNC-Steuerung laufen, bevor Sie Material zerspanen.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
