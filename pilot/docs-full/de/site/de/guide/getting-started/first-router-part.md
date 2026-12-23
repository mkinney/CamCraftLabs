+++
title = "Ihr erstes Bauteil auf dem CNC-Router"
description = "Ein Bauteil aus Plattenmaterial auf der Sienci AltMill 4x4 (grblHAL) programmieren und die Ausgabe für RichAuto-DSP-A11-Werkstattrouter vorbereiten."
weight = 5
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Anleitung führt durch einen CNC-Router-Auftrag in Plattenmaterial, von der Einrichtung des Rohteils bis zu einer geprüften `.nc`-Datei, mit dem Maschinenprofil **Sienci AltMill 4x4** von CamCraft und dem integrierten Postprozessor **grblHAL** (`assets/posts/grblhal.cps`), dazu Werkstatthinweise für **RichAuto DSP A11**-Router mit Handbediengerät.

Begleitprojekt im Repository: `examples/first-router-part.camproj` (Halterungsplatte mit `140 × 100 × 12 mm`, zentriert auf einem Plattenrohteil mit `200 × 160 × 12 mm`). Sie können es in der App mit **Open** öffnen oder ohne Oberfläche über die [CLI-Anleitung](@/guide/automate/cli.md) ausführen:

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Schritt für Schritt: von einer 2D-Zeichnung zu einem Router-Programm

Die folgenden Abschnitte erläutern das Bauteil des Begleitprojekts im Detail. Dieselben Schritte gelten allgemein für jedes Plattenbauteil, das nach einer 2D-Zeichnung geschnitten wird:

1. **Platte und Maschine einrichten.** Laden Sie Ihre Router-Maschine (zum Beispiel **Tormach 24R** oder **Sienci AltMill 4x4**), legen Sie auf der Seite **Stock** ein **Box**-Rohteil an, das zur Dicke und zu den Abmessungen Ihrer Platte passt, und importieren Sie Ihre 2D-DXF-Kontur auf die Oberseite des Rohteils.
2. **Die Kontur mit Haltestegen schneiden.** Fügen Sie einen Arbeitsgang **2D Contour** auf der äußeren Profilkette hinzu, wählen Sie einen Schaftfräser mit flacher Stirn (zum Beispiel `EM-0400-2FL`) und stellen Sie auf der Registerkarte **Passes** die Werte **Tab count**, **Tab width** und **Tab height** ein, damit das Bauteil beim untersten Durchgang an der Platte gehalten bleibt. Die Stege sind aktiv, wenn `Tab count` größer als `0` ist; es gibt keinen separaten Schalter. Klicken Sie auf **Generate** und prüfen Sie die Werkzeugbahn im Ansichtsfenster.
3. **Postprozessor ausführen und Luftschnitt fahren.** Klicken Sie auf **Post**, um die G-Code-Datei für die Steuerung Ihres Routers zu schreiben. Fahren Sie vor dem Schneiden von Material immer einen trockenen Luftschnitt oberhalb der Opferplatte.

## Maschine, Plattenrohteil und G54 an der Ecke

1. **Router-Profil und Postprozessor wählen.** Öffnen Sie die Maschinenauswahl und wählen Sie **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, Hauptspindel `1200–24000 RPM`). Stellen Sie den Postprozessor auf **grblHAL** (`grblhal.cps`) ein. Unter [Maschinen](@/guide/check-and-post/machines.md) ist beschrieben, wie CamCraft Router unter der Maschinenart `mill` abbildet.
2. **Plattenrohteil definieren (`Setup > Stock`).** Verwenden Sie ein `Box`-Rohteil mit `200 × 160 × 12 mm` um das Modell mit `140 × 100 × 12 mm`. So bleibt auf allen vier Seiten ein Spannrand von `30 mm` für Spannpratzen am Umfang, Messingschrauben oder doppelseitiges Klebeband auf Ihrer Opferplatte aus MDF.
3. **Spannpratzen modellieren, wenn sie nahe an einem Schnitt liegen.** CamCraft hat noch keinen eigenen Generator für Opferplatten, Vakuum-Maschinentische oder Spannpratzen für Router. Modellieren Sie die realen Spannpratzen als Vorrichtungen (siehe [Spannmittel für Werkstücke](@/guide/set-up/workholding.md)) oder halten Sie die Rückzugshöhe sicher über den Köpfen der Befestigungselemente.
4. **Einen Werkstücknullpunkt an der Ecke setzen (`G54`).** Legen Sie in **Setup > Origin** den Punkt `G54` auf die **vordere linke obere Ecke** des Plattenrohteils (`X = -100`, `Y = -80`, `Z = 12` in Dokumentkoordinaten). Im vom Postprozessor ausgegebenen G-Code (`G54`) bleibt jede X/Y-Koordinate positiv innerhalb von `0..200 mm × 0..160 mm`. Die Schnitttiefen sind relativ zur Plattenoberseite negativ: Die Kontur reicht bis `-12 mm`, und der Bohrer reicht für den Durchbruch bis `-14.803 mm` (`1 mm` über den vollen Durchmesser hinaus plus `1.803 mm` für die `118°`-Bohrerspitze unterhalb des `12 mm` dicken Rohteils). Das passt zu einer Z-Antastplatte an der Ecke oder einem Nullpunkt-Taster, der auf der Platte liegt. Mehr zur Ausrichtung des Werkstückkoordinatensystems finden Sie unter [Einheiten und Koordinaten](@/guide/reference/units-and-coordinates.md).

## Werkzeugauswahl (flacher Schaftfräser und Bohrer)

Öffnen Sie **Setup > Tools** und fügen Sie zwei Katalogwerkzeuge hinzu:

- **Flacher Schaftfräser (`EM-0600-4FL`):** Durchmesser `6 mm`, Eckenradius `0 mm`, Span-Nutlänge `15 mm`, Schaftdurchmesser `8 mm`, `9500 RPM`, Vorschub `1800 mm/min`. Die flache Stirn schneidet die Bodenfläche der Tasche und das Außenprofil mit demselben Werkzeug. Vergleichen Sie vor dem Konturfräsen immer die nutzbare Span-Nutlänge mit der Plattendicke: Hier überragen die `15 mm` langen Schneiden die `12 mm` dicke Platte mit Reserve, während eine `18 mm` dicke Platte den breiteren `8 mm`-Schaft gegen die noch nicht geschnittene Wand des Rohteils drücken und eine Ablehnung wegen der nutzbaren Reichweite des Werkzeugs auslösen würde.
- **Bohrer (`DR-0600`):** `6 mm`-Spiralbohrer (Span-Nutlänge `18 mm`, `7500 RPM`, Vorschub `620 mm/min`) für die vier `Ø6.2 mm`-Befestigungsbohrungen an den Ecken. Der Spiralbohrer stellt die Durchgangsbohrungen her, bevor die Schnitte beim Fräsen das Bauteil lösen.

Bei trockenem Holz, MDF oder Sperrholz stellen Sie in jedem Arbeitsgang **Coolant = Off** ein, damit der Postprozessor die Kühlmittel-Überflutung (`M8`) nicht einschaltet. Siehe [Werkzeuge](@/guide/set-up/tools.md) und [Aufspannungen](@/guide/set-up/setups.md).

## Reihenfolge der Schnitte und Arbeitsgänge

Legen Sie die Reihenfolge der Arbeitsgänge von innen nach außen fest, damit die umgebende Platte das Bauteil bis zum allerletzten Schnitt starr hält (siehe [Reihenfolge der Arbeitsgänge](@/guide/check-and-post/order-of-operations.md) und [2D-Arbeitsgänge](@/guide/operations/operations-2d.md)):

1. **`Drill1` (Drill tab > Drill).** Klicken Sie bei `router-part` auf **Detect holes**, um die vier Durchgangsbohrungen zu übernehmen, solange die Platte noch vollständig unversehrt ist. Belassen Sie **Cycle** auf `Auto` (der Postprozessor `grblhal.cps` gibt `G73` als Tieflochbohren mit Spanbruch aus, wenn eine Zustelltiefe von `4 mm` eingestellt ist), **Clearance** auf `Top of stock + 15 mm`, **Retract** auf `Top of stock + 5 mm` und **Coolant = Off**. Die erkannten Durchgangsbohrungen enthalten `1 mm` Durchbruch über den vollen Durchmesser hinaus (plus die `1.803 mm` der `118°`-Bohrerspitze) unterhalb des `12 mm` dicken Rohteils: Der vom Postprozessor ausgegebene Bohrgrund liegt bei `-14.803 mm` in `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` für die erste Bohrung). Prüfen Sie diese Tiefe, bevor Sie den Bohrer einsetzen.
2. **`2D Pocket1` (Registerkarte 2D > Pocket).** Wählen Sie mit `EM-0600-4FL` die Bodenfläche der zentralen Tasche mit den Maßen `50 × 30 × 4 mm`. Verwenden Sie die Strategie `Waterline`, **Entry = Helix** (Helixradius `1.2 mm`), eine seitliche Zustellung von `3 mm`, eine Schnitttiefe von `2 mm`, einen Vorschub beim Eintauchen von `400 mm/min` und **Coolant = Off**.
3. **`2D Contour1` (Registerkarte 2D > Contour – zuletzt, mit Haltestegen).** Wählen Sie die äußeren unteren Kantenketten von `router-part` und verwenden Sie denselben flachen Schaftfräser `EM-0600-4FL`, sodass bei `Drill` -> `Pocket` -> `Contour` nur ein manueller Werkzeugwechsel anfällt (`T1 M6` -> `T2 M6`):
   - Lassen Sie **Side = Outside** und die Fräserradiuskorrektur auf **In computer** (`G40`).
   - Setzen Sie **Top** auf `Top of stock (0 mm)`, **Bottom** auf `Bottom of stock (0 mm)` und **Stepdown** auf `4 mm` (drei Tiefendurchgänge: `-4`, `-8`, `-12 mm`).
   - Stellen Sie auf der Registerkarte **Passes** die Haltestege ein: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Im letzten Durchgang auf voller Tiefe überbrückt der Fräser vier `8 mm` breite Stege am Umfang, sodass die fertige Halterung an der Platte befestigt bleibt, statt sich loszureißen und in den Fräser zu geraten.

## Simulieren, Sicherheitsabstände prüfen und per Postprozessor als `.nc` ausgeben

Klicken Sie auf **Simulate**, gehen Sie mit dem Schieberegler `Drill1` -> `2D Pocket1` -> `2D Contour1` durch und prüfen Sie **Deviate**:

- Prüfen Sie, dass es `0` Konturverletzungen gibt, und vergewissern Sie sich, dass die vier Haltestege am Umfang mit dem äußeren Plattenrest verbunden bleiben.
- Kleine Innenecken-Verrundungen von `3 mm` bleiben in den scharfen `90°`-Ecken der Tasche stehen (Restmaterial, das ein runder `6 mm`-Schaftfräser zurücklässt, keine Konturverletzung).
- Prüfen Sie den Sicherheitsabstand sowohl für die Kontur (`-12 mm` Z in `G54`) als auch für den Durchbruch des Bohrers (`-14.803 mm` Z: `1 mm` über den vollen Durchmesser hinaus plus `1.803 mm` Bohrerspitze unterhalb des `12 mm` dicken Rohteils). Vergewissern Sie sich, dass die Opferplatte dieses Eindringen zulässt und dass alle Schrauben und sonstigen Befestigungselemente über die gesamten Schnitttiefen außerhalb der Werkzeugbahnen von Bohrer und Kontur liegen.

Klicken Sie auf **Post** (mit ausgewähltem **grblHAL**), um `first-router-part.nc` zu schreiben. Ein gültiges Programm beginnt mit dem metrischen Programmkopf von `grblhal.cps`, hebt vor jedem `T<n> M6` über `G53 G0 Z0` ab, führt `G54` aus, `G73`-Bohren mit Spanbruch für `Drill1`, helixförmiges Eintauchen für `2D Pocket1` und Umfangsdurchgänge mit Stegen für `2D Contour1` und endet sauber mit `G53 G0 Z0` / `M30` (und gibt keine `G43`-, `G49`- oder `%`-Zeilen aus):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Häufige Ablehnungen bei Portalfräsen

Mehrere Sicherheitssperren schützen Portalfräsen-Aufträge, bevor eine `.nc`-Datei geschrieben wird (siehe [Ausgabe per Postprozessor und Verifikation](@/guide/check-and-post/posting.md) und [Referenz der Ablehnungen](@/guide/reference/refusals.md)):

- **Fräserradiuskorrektur `G41` / `G42`:** `grblhal.cps` lehnt die Korrektur Control (in der CNC-Steuerung) oder Wear (Verschleiß) ab und nennt sie dabei beim Namen (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Lassen Sie **In computer** ausgewählt.
- **Synchrongewindebohren (`G84`):** `grblhal.cps` lehnt `G84`-Bearbeitungszyklen zum Gewindebohren ab (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Fehlende Sicherheitshöhe oder Rückzugshöhe / `AfterOperation::Home`:** `grblhal.cps` lehnt einen Arbeitsgang ohne angegebene Sicherheits- oder Rückzugsebene ab und lehnt eine `Home`-Aktion nach einem Arbeitsgang ab.
- **Grenzen der Spindeldrehzahl:** Drehzahlwerte über `24000` (oder negative/nicht endliche Werte) werden anhand des Drehzahlbereichs der Arbeitsspindel von `Sienci AltMill 4x4` abgelehnt.
- **Antasten mit grblHAL:** Antast-Arbeitsgänge werden von `grblhal.cps` abgelehnt.
- **Nutzbare Reichweite bis zum Schaft und Kollisionen mit Maschinentisch / Spannvorrichtungen:** Tiefe Ausschnitte, die bei größerem Schaft die nutzbare `flute_len` überschreiten, oder Werkzeugbahnen, die mit Spannvorrichtungen oder Z-Grenzen kollidieren, bestehen die Verifikation nicht und blockieren die Ausgabe per Postprozessor.

## Werkstatt-Portalfräsen mit RichAuto DSP A11

CamCraft liefert den eigenen Postprozessor `richauto.cps` für **RichAuto DSP A11** mit. Er schreibt metrische `.mmg`-Dateien. Die Maschinenprofile für Laguna und Grizzly werden noch nicht mitgeliefert; konfigurieren und prüfen Sie eine Maschinendatei für Ihre Portalfräse. Das obige grblHAL-Programm ist kein RichAuto-Programm.

Der RichAuto-Postprozessor verwendet standardmäßig ein Werkzeug pro Programm. Ein manueller Wechsel innerhalb eines Programms erfordert die Postprozessor-Option `ReadT`, ein auf Read T eingestelltes Handbediengerät und eine Maschinendatei, die manuelle Werkzeugwechsel angibt. Befolgen Sie diese Verfahren zur Vorbereitung der Steuerung aus öffentlichen OEM-Bedienungsanleitungen zum RichAuto DSP A11:

- **Formatierung des USB-Sticks (`FAT16` / `FAT32`) und `8.3`-Dateinamen:** Formatieren Sie den USB-Stick als **`FAT32`** (oder `FAT16`; Sticks mit `2–8 GB` sind in der Regel am zuverlässigsten – vermeiden Sie exFAT und NTFS) und benennen Sie jede Datei streng nach dem **`8.3`**-Schema in ASCII-Großbuchstaben ohne Leerzeichen (zum Beispiel `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Kopieren Sie Programme, die größer als einige hundert Kilobyte sind, vor dem Drücken von Start von `U-Disk` in den internen DSP-Speicher (`512 MB`), damit USB-Verbindungsabbrüche die Bewegung nicht mitten im Schnitt anhalten können.
- **`G Code Setup` prüfen (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Stellen Sie **`AbsCntr = Off`** ein, damit inkrementelle Bogenmittelpunkte (`I`/`J`, passend zu `G91.1`) verwendet werden, statt `I`/`J` als Mittelpunktkoordinaten im Absolutmaß zu interpretieren, was kleine Bögen zu ausladenden Kreisen verfälscht.
  - Prüfen Sie vor dem Zerspanen des Rohteils `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` und `Ign G40` anhand der Verdrahtung Ihrer Portalfräse.
- **Kalibrieren Sie Ihren Z-Antastklotz (`C.A.D Thickness`):** Messen Sie die Höhe des Antastklotzes aus Aluminium oder Messing mit einem Messschieber in Millimetern und speichern Sie genau diesen Wert unter **`MENU -> Machine Setup -> C.A.D Thickness`**. Verfahren Sie X und Y im Tippbetrieb zur vorderen linken Ecke Ihrer Platte (`G54` `(0, 0)`) und drücken Sie **`XY→0`**, um den X/Y-Werkstücknullpunkt zu setzen. **`ORIGIN/OK`** kehrt zum vorhandenen Werkstücknullpunkt zurück; der Nullpunkt wird damit nicht gesetzt. Siehe das [OEM-Handbuch zum RichAuto A11, Abschnitte 2.3 und 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Legen Sie den Antastklotz flach auf die Oberfläche der Platte unter den Fräser (schließen Sie bei Bedarf die Masseklemme an) und drücken Sie **`ON/OFF + MENU`**, um Z automatisch zu nullen (oder tasten Sie mit einem Papierstreifen an und nullen Sie Z manuell).
- **Verwenden Sie mit den Standardeinstellungen des Postprozessors eine `.mmg`-Datei pro Werkzeug.** Unterdrücken Sie in CamCraft die Arbeitsgänge des anderen Werkzeugs, wählen Sie den Postprozessor RichAuto DSP A11 und geben Sie pro Fräswerkzeug eine Datei mit **nur einem Werkzeug** aus: `DRILL1.MMG` für `DR-0600`, dann `MILL1.MMG` für `EM-0600-4FL`. Prüfen Sie vor einem **Luftschnitt** oberhalb des Werkstücks das Programm und die Einstellungen am Handbediengerät auf den vorgesehenen Werkstücknullpunkt und Sicherheitsabstand. Die Bedingungen für einen manuellen Wechsel innerhalb eines Programms sind oben genannt.

## Screenshot-Checkliste

Die Headless-Aufnahme der Benutzeroberfläche ist verfügbar. Die folgenden Bilder für die Anleitung müssen noch aufgenommen und geprüft werden:

- Rohteilquader (`200 × 160 × 12 mm`), Modell der Halterung und `G54`-Nullpunkt vorne links
- Helixförmige Rampe von `2D Pocket1` und konzentrische Waterline-Durchgänge in der zentralen Vertiefung
- Werkzeugbahn von `2D Contour1` am Umfang mit den vier `8 mm` breiten Haltestegen im letzten Durchgang
- Ansicht des Materialabtrags mit `Simulate` + `Deviate` an der fertigen Halterung mit Stegen

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
