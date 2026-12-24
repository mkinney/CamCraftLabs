+++
title = "Vom Modell zur Maschine"
description = "Wie ein Bauteil vom 3D-Modell zur laufenden Maschine gelangt: CAD, CAM, Postprozessor, CNC-Steuerung und Maschine, und wo die Maschinendatei (.mch) und der Postprozessor (.cps) hingehören."
weight = 0
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Seite beantwortet die Fragen, die neue Anwender zuerst stellen. Was ist ein Postprozessor? Wie unterscheidet er sich von der Maschinendatei? Welcher Postprozessor passt zu meiner CNC-Steuerung? Welche Datei übernehme ich aus meinem CAD-Programm? Wo ordnet sich der 3D-Druck ein? Jeder Abschnitt verlinkt auf die Seite mit den Einzelheiten.

<a id="the-five-steps"></a>

## Die fünf Schritte

Ein Bauteil durchläuft fünf Schritte. Jeder Schritt übergibt etwas an den nächsten.

| Schritt | Was sie bewirkt | Beispiele | Gibt weiter |
|---|---|---|---|
| 1. **CAD** | Zeichnet die Form. Es weiß nichts über Werkzeuge oder Maschinen. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Legt Rohteil, Spannmittel, Werkzeuge und Arbeitsgänge fest. Erzeugt die Werkzeugbahn und prüft sie dann auf Konturverletzungen und Kollisionen. | CamCraft | CL-Daten (im Projekt), gespeichert als `.cc` |
| 3. **Post** | Übersetzt die neutrale Werkzeugbahn in den G-Code-Dialekt einer bestimmten CNC-Steuerung: Wörter, Zahlenformat, Programmkopf, Werkzeugwechsel, Kühlschmierstoff. | Die `.cps`-Postprozessoren, die CamCraft mitliefert | G-Code (`.nc` und andere Dateiendungen) |
| 4. **CNC-Steuerung** | Liest den G-Code Zeile für Zeile und steuert die Motoren an. Jede Marke spricht ihren eigenen Dialekt und weist zurück, was sie nicht kennt. | PathPilot, Mach3 und Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Das laufende Programm, mit den Werkzeugkorrekturen und Nullpunktverschiebungen des Bedieners |
| 5. **Machine** | Achsen, Arbeitsspindel oder Draht, Werkzeugwechsler, Rundtisch. Die Größe und die Grenzen der Maschine bestimmen, was möglich ist. | Tormach, Sienci AltMill, Haas | Späne (oder Funken) |

CamCraft deckt die Schritte 2 und 3 ab. Ein CAD-Programm deckt Schritt 1 ab. Die Schritte 4 und 5 sind Sache der Werkstatt: Die CNC-Steuerung kommt mit der Maschine.

Der Postprozessor ist ein Übersetzer und nicht mehr. Wenn die Werkzeugbahn falsch ist, schreibt der Postprozessor getreu falschen Code. Deshalb prüft CamCraft das Programm, bevor es ausgegeben wird. Siehe [Postprozessor-Ausgabe](@/guide/check-and-post/posting.md) und [Eigenheiten von Postprozessor und Maschine](@/guide/fundamentals/post-and-machine.md).

## Dialogprogrammierung: die Abkürzung an der Maschine

Die **Dialogprogrammierung** überspringt die Schritte 1 bis 3. An der CNC-Steuerung füllt der Bediener für eine einfache Aufgabe ein Formular aus (einen Block planfräsen, eine rechteckige Tasche fräsen, einen Lochkreis bohren, ein Gewinde schneiden), und die CNC-Steuerung schreibt den G-Code selbst. Es gibt kein CAD-Modell, kein CAM und keinen Postprozessor.

- **Geeignet für:** schnelle Einzelstücke und einfache Formen. Das geht an der Maschine schnell, und es ist kein Computer nötig.
- **Verwenden Sie stattdessen CAD und CAM für:** echte 3D-Formen, viele Arbeitsgänge, Wiederholteile und alles, was Sie vor dem Schnitt simulieren und auf Konturverletzungen prüfen wollen.

Beispiele für CNC-Steuerungen mit Dialogprogrammierung sind PathPilot Conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS und die Dialogseite einer Drahterosions-CNC-Steuerung von Sodick. Viele Werkstätten nutzen beides: die Dialogprogrammierung für schnelle Arbeiten, CAM für alles Übrige. CamCraft ersetzt keine CNC-Steuerung mit Dialogprogrammierung.

## Arten von CNC-Maschinen

Die fünf Schritte sind bei jeder Art von Maschine gleich. Was sich ändert, ist die Art, wie die Maschine Material abträgt, und damit, welche Arbeitsgänge, welche Maschinendatei und welchen Postprozessor Sie brauchen. [Maschinentypen](@/guide/check-and-post/machines.md) führt auf, was jede Art erlaubt.

| Art | Trägt Material ab durch | Beispielmaschinen | In CamCraft |
|---|---|---|---|
| Fräsmaschine (3 Achsen) | einen rotierenden Fräser, das Bauteil steht fest | Tormach 770MX und 1100MX, Haas VF-2, Makera Carvera, LinuxCNC-Fräsmaschinen | Ja |
| Fräsmaschine mit 4. oder 5. Achse | einen Fräser sowie einen Rundtisch oder Schwenkkopf | Tormach mit einem microARC 4 | Ja: 3+1, 4 Achsen und 5 Achsen (siehe [Mehrachsbearbeitung](@/guide/multi-axis/_index.md)) |
| Router | eine schnelle Arbeitsspindel über einem großen, flachen Maschinentisch | Sienci AltMill, Tormach 24R | Ja |
| Drehmaschine | ein feststehendes Werkzeug, das Bauteil rotiert | Tormach 8L, 15L, 15LX | Ja: Drehen (siehe [Drehbearbeitung](@/guide/operations/operations-turning.md)) |
| Plasma | einen elektrischen Lichtbogen durch das Blech | Tormach 1300PL | Ja (siehe [Plasma](@/guide/operations/operations-plasma.md)) |
| Wasserstrahl | einen Hochdruckstrahl aus Wasser und Abrasivmittel | Wasserstrahl-Maschinendateien, die Sie schreiben | Der Arbeitsgang Waterjet Profile und der Postprozessor `waterjet-iso.cps`. Es wird keine Maschinendatei für Wasserstrahl mitgeliefert. Siehe [Wasserstrahl](@/guide/operations/operations-waterjet.md). |
| Drahterodieren | Funken von einem dünnen Draht, das Bauteil im Wasser | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Ja: Drahtkontur (Wire Contour). Die Postprozessoren für die Drahterosion sind unter [Postprozessor-Ausgabe](@/guide/check-and-post/posting.md#post-processors) aufgeführt. Siehe [Erodieren](@/guide/operations/operations-edm.md). |
| Senkerodieren | Funken von einer geformten Elektrode | Jede Senkerodiermaschine mit Wörtern im ISO-Stil | Eine generische Vorlage `sinker-edm.mch` und der Postprozessor `sinker-iso.cps`. Die EDM-Codes der Maschine tragen Sie ein. |

## 3D-Druck ist ein anderer Weg

Um ein Bauteil zu **drucken**, statt es zu zerspanen, lautet die Kette **CAD, dann STL (oder 3MF), dann ein Slicer, dann der Drucker**. Der Slicer zerlegt das Modell in Schichten und schreibt den G-Code des Druckers. Das liegt **außerhalb des Funktionsumfangs von CamCraft**. CamCraft erstellt Werkzeugbahnen zum Zerspanen, keine Schichten zum Drucken.

- **Open-Source-Slicer:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Kommerzielle Slicer:** Simplify3D. Für Harzdrucker: Lychee Slicer und Chitubox.

Die meisten Druckerhersteller verweisen Sie auf einen davon. Verwenden Sie den, der ein Profil für Ihren Drucker hat.

<a id="design-files-native-and-neutral"></a>

## Konstruktionsdateien: nativ und neutral

Jedes CAD-Programm speichert seine eigene **native** Datei. Sie enthält die vollständige Feature-Historie (Skizzen, Extrusionen und Verrundungen, die Sie noch bearbeiten können). Eine **neutrale** Datei wie STEP enthält nur die endgültige Form, sodass jedes Programm sie lesen kann.

| Datei | Von | Art | Lässt sich in CamCraft öffnen? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Nativ | Ja, direkt |
| `.step`, `.stp` | Jedes CAD-Programm (Export) | Neutral, nur die Form | Ja, direkt |
| `.f3d` | Fusion | Nativ | Nein. CamCraft lehnt die Datei ab und nennt sie dabei beim Namen. Exportieren Sie STEP, oder konvertieren Sie die Datei mit Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Nativ | Nein. Exportieren Sie STEP, oder konvertieren Sie die Datei mit Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Nativ | Nein. Exportieren Sie STEP, oder konvertieren Sie die Datei mit Dutchman. |
| `.stl`, `.obj` | 3D-Druck, Scans | Nur Dreiecke | Ja, aber es gibt keine echten Kurven oder Flächen. Siehe [Erster Start](@/guide/getting-started/first-run.md). |
| `.dxf` | 2D-Zeichnungen | 2D-Profile | Ja, als Profil auf dem Rohteil. Siehe [Ein DXF-Profil platzieren](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, Logos, Schilder | 2D-Vektorgrafik | Ja, als Profil auf dem Rohteil, über die `import_svg`-Befehle von MCP und Skript. Das Desktop-Fenster hat noch keinen SVG-Menüeintrag. |

Aus dem CAD-Programm eines anderen führen zwei Wege:

- **STEP exportieren.** Dabei bleibt nur die Form erhalten, und das funktioniert überall.
- **Mit Dutchman konvertieren.** Dabei bleibt eine bearbeitbare Historie in SolidCraft erhalten.

**Dutchman** ist ein eigenständiger Konverter von nativen CAD-Dateien in SolidCraft-Konstruktionen. Er liest native Dateien aus mehreren CAD-Programmen und schreibt eine SolidCraft-Konstruktion (`.sc`). Er erhält bearbeitbare Features, wo sie sich abbilden lassen, und er erhält die endgültige Form, wo das nicht geht. Danach bearbeitet SolidCraft die Konstruktion, und CamCraft fertigt das Teil. Dutchman befindet sich in einem frühen Entwicklungsstadium: Prüfen Sie im Ergebnis, was übernommen wurde. Er ist nicht Teil von CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Wer welche Schritte abdeckt

| Suite | CAD | CAM | Postprozessor | CNC-Steuerung | Maschine | Hinweis |
|---|---|---|---|---|---|---|
| SolidCraft und CamCraft | Ja | Ja | Ja | | | Zwei Apps. CamCraft öffnet `.sc` und STEP direkt und liefert eigene Postprozessoren mit. |
| Fusion | Ja | Ja | Ja | | | Eine App für Konstruktion, CAM und Postprozessoren. |
| SolidWorks und ein CAM-Add-in | Ja | Ja | Ja | | | CAD von SolidWorks. CAM und Postprozessoren vom Add-in. |
| Tormach und PathPilot | | | | Ja | Ja | Der Maschinenhersteller liefert die CNC-Steuerung mit. PathPilot basiert auf LinuxCNC. |
| Mach3 oder Mach4 | | | | Ja | | Ein PC-Programm als CNC-Steuerung für viele Hobby- und Nachrüstmaschinen. Es benötigt ein Motion-Board. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Maschinendatei und Postprozessor: was jeweils beantwortet wird

Beide Dateien beschreiben die Maschinenseite, aber für unterschiedliche Leser. Die **Maschinendatei** ist für CamCraft. Der **Postprozessor** ist für die CNC-Steuerung.

**Maschinendatei (`.mch`): „Was kann diese Maschine physisch leisten?“**

- Verfahrwege und Grenzen der Achsen (X, Y, Z, Rundachsen A und B, Drahtachsen U und V).
- Kinematik: wo eine Rundachse liegt und in welche Richtung sie dreht.
- Drehzahlbereich und Leistung der Spindel sowie Vorschubgrenzen.
- Größe des Werkzeugwechslers.
- Bei der Drahterosion: die EDM-Codes und die Drahtdaten der Maschine.
- Welchen Postprozessor CamCraft für die Maschine anbietet, wenn die Datei einen angibt.

CamCraft verwendet sie zum Planen und zum Prüfen. Es weist eine Werkzeugbahn zurück, die die Maschine nicht erreichen kann. **Show work envelope** zeichnet den Verfahrweg der Maschine als Umriss in der Ansicht. Ein Beispiel ist `assets/machines/tormach-770mx-microarc4.mch`. Siehe [Maschinentypen](@/guide/check-and-post/machines.md).

**Postprozessor (`.cps`): „Wie will diese CNC-Steuerung es geschrieben haben?“**

- G-, M- und T-Wörter, und welche davon die CNC-Steuerung akzeptiert.
- Zahlenformat (Dezimalpunkt, Stellen, Zoll oder mm).
- Programmkopf, Werkzeugwechsel, Kühlschmierstoff und Programmende.
- Kreisbögen (I/J oder R), feste Bearbeitungszyklen und Werkstücknullpunkte.
- Einzelheiten des Dialekts, etwa Heidenhain Klartext gegenüber DIN/ISO.

Ein Beispiel ist `assets/posts/tormach.cps`. Siehe [Postprozessor-Ausgabe](@/guide/check-and-post/posting.md#post-processors).

Ein Postprozessor kann viele Maschinen bedienen. Mehrere Maschinendateien teilen sich zum Beispiel den Postprozessor für Tormach PathPilot. Eine Maschine braucht den Postprozessor, dessen Sprache ihre CNC-Steuerung spricht. Eine Maschinendatei allein bedeutet nicht, dass es einen passenden Postprozessor gibt.

## Werkzeuge: das Dritte, was der Postprozessor braucht

Neben dem Bauteil und der Maschine braucht CAM Ihre **Fräser und Schneidwerkzeuge**: Durchmesser, Schneidenzahl, Eckenradius, Länge und Werkzeugaufnahme. Die CNC-Steuerung hat ihre eigene **Werkzeugtabelle**: Platznummern sowie die Längen und Durchmesser, die sie gemessen hat. Die **Nummer** des Werkzeugs verbindet beides. Der Postprozessor schreibt `T5 M6`, und die CNC-Steuerung schlägt Werkzeug 5 nach.

| In CamCraft | Import und Export |
|---|---|
| Ein eingebauter **Katalog** gängiger Werkzeuge zur Auswahl | `.camtools`: die eigene Bibliothek von CamCraft, mit Werkzeugaufnahmen |
| Ihre **Bibliothek**: Werkzeuge speichern und projektübergreifend wiederverwenden | `.csv`: die Werkzeugtabelle von Tormach PathPilot |
| **Werkzeugaufnahmen**: aus der Bibliothek der Werkzeugaufnahmen wählen oder das Profil einer Werkzeugaufnahme zeichnen | `.TCM`: die Werkzeugbibliothek von Hurco WinMax |
| **Werkzeugnummern**, die Sie passend zu den Magazinplätzen Ihrer Maschine festlegen | |

Beim Import einer Tabelle der Steuerung werden deren Werkzeugnummern übernommen, sodass die ausgegebenen Programme die richtigen Werkzeuge aufrufen. Die Schritte, die Importmodi und die Grenzen finden Sie unter [Werkzeuge und Werkzeugbibliotheken](@/guide/set-up/tools.md).

## Was CamCraft importiert und exportiert

| | Import | Export |
|---|---|---|
| **Bauteilmodell** | STEP, `.sc`, STL, OBJ | Bleibt im Projekt |
| **Konturen** | DXF, SVG | Bleibt im Projekt |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, Werkzeugkörper-Modelle | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | Maschinendateien (`.mch`) | Wird im Projekt bearbeitet und gespeichert |
| **Fixtures** | Modelle von Maschinenschraubstöcken und Spannvorrichtungen. Siehe [Spannmittel](@/guide/set-up/workholding.md). | |
| **Program** | | G-Code über den gewählten Postprozessor sowie Aufspannpläne |
| **Projekt** | `.cc` (ältere Dateien: `.camproj`) | `.cc` (alles oben Genannte in einer Datei; eine `.camproj`-Datei lässt sich weiterhin öffnen) |

## Paare aus Maschine und Postprozessor

Diese Maschinendateien und Postprozessoren werden mit CamCraft ausgeliefert. Eine Maschinendatei ist ein Ausgangspunkt: Prüfen Sie ihren Verfahrweg, ihre Werkzeuge und ihren Sicherheitsabstand anhand Ihrer Maschine. Die vollständige Liste finden Sie unter [Ausgabe über den Postprozessor](@/guide/check-and-post/posting.md#post-processors).

| Maschine | CNC-Steuerung | Maschinendatei | Postprozessor | Status |
|---|---|---|---|---|
| Tormach 770MX mit microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Im Lieferumfang |
| Tormach 1300PL Plasma | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Im Lieferumfang |
| Sienci AltMill 2x4, 4x4 und 4x8 | grblHAL | `sienci-altmill-4x4.mch` und die beiden anderen Größen | `grblhal.cps` | Im Lieferumfang |
| Haas-Fräsmaschinen | Haas | `haas-vf2.mch` und weitere | `haas.cps` | Im Lieferumfang |
| Fräsmaschine mit einer Heidenhain-CNC-Steuerung | Heidenhain TNC (DIN/ISO) | Keine eigene | `heidenhain.cps` | Im Lieferumfang |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Im Lieferumfang |
| LinuxCNC-Fräsmaschine | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Im Lieferumfang |
| Mach3-Fräsmaschine | Mach3 | Vorlagen aus der Mach3-Ära: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Im Lieferumfang. Wählen Sie den Postprozessor manuell aus und prüfen Sie die installierte CNC-Steuerung. |
| Mach4-Fräsmaschine | Mach4 | Keine eigene | `mach4.cps` | Im Lieferumfang |
| Sodick ALC400G Drahterosion | **Nicht bestätigt.** Der Postprozessor ist für Mark 21 / EX21 geschrieben. | `sodick-alc400g.mch` | `sodick-wire.cps` | Im Lieferumfang. Wählen Sie den Postprozessor manuell aus. Es ist nicht bestätigt, dass die CNC-Steuerung der ALC400G zum Mark-21-Postprozessor passt. |
| Sodick LN2W Drahterosion (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Im Lieferumfang. Nur Millimeter. Ersetzen Sie vor dem Schnitt die Beispiel-Technologiewerte (Bedingungen, Führungshöhen) durch die Werte Ihrer CNC-Steuerung. |
| Brother HS-70A Drahterosion | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Entwurf, nicht an einer CNC-Steuerung verifiziert. Geben Sie die Verfahrwege ein und ersetzen Sie die Beispielbedingungen. Lesen Sie vor dem ersten Schnitt `docs/user-guide/brother-hs70a-first-test.md`. |

## Welchen Postprozessor wähle ich?

1. **Ermitteln Sie Ihre CNC-Steuerung.** Sehen Sie auf dem Startbildschirm oder dem Typenschild der CNC-Steuerung nach Hersteller und Modell: zum Beispiel Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL oder Sodick LN2W. Die Marke der Maschine reicht nicht aus: Ein und dasselbe Portalfräsenmodell kann mit unterschiedlichen CNC-Steuerungen ausgeliefert werden.
2. **Nehmen Sie eine genaue Übereinstimmung.** Wenn CamCraft einen Postprozessor für diese CNC-Steuerung hat, verwenden Sie ihn. Verwenden Sie die passende Maschinendatei, wenn es eine gibt.
3. **Andernfalls wählen Sie den ähnlichsten Dialekt.** Die meisten Fräsmaschinen im Fanuc-Stil lesen die Ausgabe des Fanuc-Postprozessors. LinuxCNC und PathPilot sind eng verwandt. Siemens und Heidenhain haben eigene Postprozessoren.
4. **Zuerst ein Luftschnitt.** Wenn Sie einen Postprozessor zum ersten Mal ausprobieren, fahren Sie einen Luftschnitt (Hauptspindel aus, Z angehoben). Notieren Sie jede Zeile, die die CNC-Steuerung ablehnt oder bei der sie warnt.
5. **Immer noch nichts Passendes?** Fragen Sie im [CamCraft Discord](https://discord.gg/bBWjkAgX5) oder eröffnen Sie ein Issue. Nennen Sie das Modell der CNC-Steuerung und ihre Meldungen. Beschreiben Sie, was die CNC-Steuerung verlangt. Senden Sie keine Programme, die mit anderer CAM-Software erstellt wurden.

<a id="at-the-machine"></a>

## An der Maschine

Das Programm ist geschrieben. Vor dem ersten Schnitt ins Metall geschehen an der CNC-Steuerung drei Dinge.

1. **Laden Sie das Programm.** Verwenden Sie einen USB-Stick, eine Netzwerkfreigabe oder DNC. Manche Maschinen nehmen eine SD-Karte. PathPilot, Mach4 und LinuxCNC öffnen die Datei direkt. Industrielle CNC-Steuerungen können eine Programmnummer oder einen festgelegten Dateinamen verlangen.
2. **Stellen Sie den Werkstückversatz und die Werkzeuglängen ein.**
   - Der **Werkstückversatz** (`G54` und die anderen) gibt an, wo der Bauteilnullpunkt liegt. Ermitteln Sie ihn mit einem Kantentaster oder einem Messtaster.
   - Die **Werkzeuglängen** werden durch Ankratzen ermittelt oder mit einem Werkzeugeinstellgerät gemessen und in der Werkzeugtabelle der CNC-Steuerung unter der jeweiligen Werkzeugnummer gespeichert.
   - Der Aufspannplan von CamCraft gibt an, welchen Nullpunkt und welche Werkzeuge das Programm erwartet. Siehe [Aufspannpläne](@/guide/set-up/setups.md#setup-sheets).
3. **Testen Sie es.** Fahren Sie einen **Luftschnitt** über dem Bauteil (einen Trockenlauf). Fahren Sie dann im **Einzelsatz**, wobei der **Vorschub-Override** für die ersten Bewegungen heruntergedreht ist, und halten Sie eine Hand in der Nähe von Vorschub-Halt. Prüfen Sie das erste Eintauchen und jeden Werkzeugwechsel, bevor Sie das Programm laufen lassen. Siehe [Programm einfahren](@/guide/fundamentals/proving-out.md).

## So können Sie CamCraft helfen, Ihre Maschine zu unterstützen

Die meisten neuen Maschinen und Postprozessoren verdanken wir Besitzern, die uns mitteilen, was ihre CNC-Steuerung tut. Prüfungen an echten Maschinen sind der beste Nachweis, den wir bekommen können.

**Bitte teilen Sie uns mit:**

- **Ihre Maschine und CNC-Steuerung:** Hersteller, Modell, Modell der CNC-Steuerung und Softwareversion, vom Startbildschirm oder vom Typenschild.
- **Die Handbücher des Herstellers:** Programmier- oder Bedienungsanleitungen sowie G-, M- und T-Code-Listen des Herstellers der Maschine oder der CNC-Steuerung, als PDF oder Link.
- **Was Ihre CNC-Steuerung akzeptiert**, in Ihren eigenen Worten. Zum Beispiel: „sie gibt bei G21 einen Alarm aus“, „sie verlangt Z0 vor dem Gewindeschneiden“, „Kreisbögen brauchen R, nicht I/J“.
- **Den genauen Wortlaut der Alarmmeldungen** und die Zeile, die jede davon ausgelöst hat.
- **Ergebnisse von Luftschnitten und Trockenläufen** mit CamCraft-Programmen, die wir Ihnen senden.
- **Die Daten Ihrer Maschine:** Verfahrwege, Drehzahlbereich der Hauptspindel, Größe des Werkzeugwechslers, Anordnung der Drehachsen, Führungshöhen.

**Bitte senden Sie uns Folgendes nicht:**

- Programme, die mit anderer CAM-Software erstellt wurden.
- Postprozessordateien aus anderen CAM-Produkten.
- Screenshots oder Dokumente anderer CAM-Software.
- Alles, was unter eine Geheimhaltungsvereinbarung (NDA) fällt, oder Dateien, die Sie nicht weitergeben dürfen.

CamCraft wird nach dem Clean-Room-Prinzip entwickelt. Es kann aus den Dokumenten des Maschinenherstellers und aus dem Verhalten Ihrer Maschine lernen. Es lernt niemals aus dem Code oder der Ausgabe eines anderen CAM-Produkts.

Senden Sie es an den [CamCraft Discord](https://discord.gg/bBWjkAgX5) oder eröffnen Sie ein Issue auf [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Begriffe, die Sie hören werden

Diese Begriffe stehen auch im [Glossar](@/guide/reference/glossary.md).

| Begriff | Bedeutung |
|---|---|
| **STEP** (`.step`, `.stp`) | Das neutrale 3D-Modellformat, das die meisten CAD- und CAM-Programme lesen. |
| **Native Datei** (`.f3d`, `.sldprt`) | Die eigene Datei eines CAD-Programms mit ihrem bearbeitbaren Feature-Verlauf. |
| **Dutchman** | Ein Konverter von nativen CAD-Dateien in SolidCraft-Konstruktionen. |
| **`.sc`** | Eine SolidCraft-Konstruktionsdatei. CamCraft öffnet sie direkt. |
| **CL-Daten** | Cutter Location (Fräserposition): die neutrale Liste der Werkzeugpositionen, die CAM vor jedem Postprozessor erzeugt. |
| **G-Code** | Das Textprogramm, das die CNC-Steuerung abarbeitet, mit einer Bewegung oder einem Befehl pro Zeile. |
| **Dialekt** | Die G-Code-Variante einer bestimmten CNC-Steuerung. Zwei CNC-Steuerungen können dasselbe Wort unterschiedlich auslegen. |
| **Work offset** (`G54` und weitere) | Die Lage des Bauteilnullpunkts auf dem Maschinentisch, vom Bediener an der Maschine eingestellt. |
| **Werkzeugkorrektur** (`H`, `D`) | Die gemessene Länge und der gemessene Radius eines Werkzeugs, in der CNC-Steuerung unter seiner Werkzeugnummer gespeichert. |
| **Magazinplatz oder Werkzeugnummer** | Die `T`-Nummer, die das Programm aufruft. Sie muss zu dem Werkzeug passen, das an diesem Platz in der Maschine eingesetzt ist. |
| **Einzelsatz** | Die CNC-Steuerung führt eine Zeile aus und wartet dann. So lässt sich ein neues Programm sicher schrittweise durchgehen. |
| **Trockenlauf oder Luftschnitt** | Das Programm ohne Zerspanung laufen lassen, um Alarme und falsche Bewegungen gefahrlos zu finden. |

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
