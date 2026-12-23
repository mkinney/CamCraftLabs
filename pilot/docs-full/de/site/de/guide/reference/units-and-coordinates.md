+++
title = "Einheiten und Koordinaten"
description = "In welcher Einheit jede Zahl angegeben ist und von welchem Bezugssystem aus jede Koordinate gemessen wird."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Die meisten Fehler bei Einheiten und Koordinaten entstehen durch die Annahme, dass zwei Zahlen dieselbe Einheit oder denselben Nullpunkt haben, obwohl das nicht zutrifft. Diese Seite führt für jede Art von Zahl in CamCraft auf, in welcher Einheit und von wo aus sie gemessen wird.

## Dokumenteinheit und Programmeinheit

Innerhalb von CamCraft ist jede Länge immer in Millimetern angegeben. Die **Dokumenteinheit** (Millimeter oder Zoll, gewählt mit der Einstellung **Units** auf der Seite Setup > Stock) ist nur eine Linse: Sie ändert, wie Längen und Vorschübe angezeigt und eingegeben werden und wie Meldungen sie angeben. Ein in Zoll eingegebener Wert wird bei der Eingabe in Millimeter umgerechnet, und die gespeicherte Geometrie und die Parameter ändern sich nicht, wenn Sie die Linse wieder zurückstellen.

Die **Einheit des Programms** ist die, die der Postprozessor schreibt, und das ist die Einheit des Dokuments: Jedem Postprozessor wird diese Wahl mitgeteilt, niemals die der Maschinendatei.

- Die meisten Postprozessoren schreiben Programme in Millimetern oder Zoll. Stellen Sie das Dokument auf Zoll und erzeugen Sie das Programm in Zoll.
- Die Postprozessoren für Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM und Sodick LN2W schreiben nur Millimeter und lehnen ein Zoll-Dokument ab, wobei die Meldung es beim Namen nennt.
- Die Auswahl für die Einheit am Programmende auf der Seite **Post** ("Program's unit" (Einheit des Programms), "Inch (G20)", "mm (G21)") legt nur fest, welches Einheitenwort ein Postprozessor, der dies unterstützt, vor dem Programmende schreibt, damit die CNC-Steuerung nicht in der anderen Einheit stehen bleibt. Mit der Standardeinstellung bleibt die eigene Einheit des Programms wirksam.

Prüfen Sie das Einheitenwort und einige Koordinaten Ihres ersten Programms, bevor Sie es ausführen.

<a id="imported-models"></a>

## Importierte Modelle

- **STEP** gibt seine Längeneinheit in der Datei an. CamCraft liest sie, bevor irgendeine Geometrie aufgebaut wird: Millimeter, Meter und andere SI-Präfixe sowie auf Umrechnung beruhende Einheiten wie Zoll werden beim Import auf Millimeter skaliert. Die Importzusammenfassung in der Statuszeile nennt die Einheit, zum Beispiel `length unit: in (stated by the file)`. Eine Datei, deren Kontexte einander widersprechen oder deren Einheit CamCraft nicht umrechnen kann, wird abgelehnt, statt die Einheit zu raten, und die Meldung nennt sie beim Namen.
- **Eine STEP-Datei, die keine Längeneinheit angibt,** wird nie in einer geratenen Einheit gelesen. Die Desktop-App fragt nach der Einheit, in der das Modell gezeichnet wurde: **Millimeters (mm)** oder **Inches (in)**. Danach importiert sie die Datei in dieser Einheit, und die Zusammenfassung meldet `stated at import`. **Cancel** importiert nichts. Die Frage erscheint beim nächsten Import dieser Datei erneut. Ein Skript oder ein MCP-Client gibt die Einheit mit `units` an (`"mm"` oder `"in"`); ohne diese Angabe wird der Import abgelehnt. Ein Werkzeughalter oder eine Spannvorrichtung aus einer solchen Datei wird abgelehnt: Exportieren Sie die Datei erneut mit ihrer Einheit.
- **STL** und **OBJ** enthalten keine Einheit. Die Leser wenden keinen Maßstab an, daher werden ihre Zahlen so übernommen, wie sie dastehen, also als Millimeter. Ein in Zoll exportiertes Modell kommt deshalb 25.4-mal zu klein an.
- **DXF- und SVG-Profile** sind 2D-Zeichnungen, die auf der oberen Fläche des Rohteils einer Aufspannung liegen (`import_dxf` und `import_svg` über MCP, `cam.importDxf` und `cam.importSvg` in Skripten). Eine DXF-Datei gibt ihre Einheit in `$INSUNITS` an. Eine SVG-Datei gibt ihre Größe in `width` und `height` des Elements `<svg>` an: mm, cm, in, pt, pc oder px (96 px pro Zoll), mit der `viewBox` für die Zeichnungseinheiten. Eine Zeichnung, die keines von beiden angibt, wird abgelehnt, wobei die Meldung sie beim Namen nennt, bis Sie die Einheit einer Zeichnungseinheit angeben (mm oder in); sie wird nie geraten. Die Y-Achse von SVG zeigt nach unten, daher spiegelt CamCraft sie: Die Zeichnung sieht so aus wie in Inkscape oder Illustrator. Kreisbögen bleiben Bögen; Bézierkurven und andere Ellipsen werden zu kurzen Linien innerhalb von 0.005 mm. Der Import wendet Gruppentransformationen an und verwendet die Bezeichnungen oder IDs der Gruppen auf oberster Ebene als Skizzenlayer. Das Einheitensuffix einer Größe wie `10MM` wird ohne Beachtung der Groß- und Kleinschreibung gelesen. Geben Sie bei einer SVG-Datei ohne physische Größe `units: "mm"` oder `units: "in"` in den Importoptionen an. Lassen Sie bei einer SVG-Datei mit Größenangabe `units` weg. Der Import überspringt Text, Bilder, Beschneidungspfade, Masken und Marker und zählt sie in der Antwort. Wandeln Sie Text vor dem Export im Editor in Pfade um. Füllung und Kontur werden nicht gelesen: Eine Form mit Kontur wird als ihre Mittellinie importiert, nicht als Umriss der Kontur. Für einen Schnitt entlang des Umrisses wandeln Sie die Kontur im Editor in einen Pfad um. Ein Stylesheet darf nur Regeln für Farbgebung und Text enthalten. Eine Datei mit einer Regel, die eine Form ausblendet, verschiebt oder in der Größe ändert, mit einem Animationselement oder mit einem Verweis auf eine DOCTYPE-Entität wird abgelehnt, wobei die Meldung dies beim Namen nennt: Der Import führt nie zum Schnitt einer Form, die der Editor in einer anderen Größe oder gar nicht anzeigt.
- **Prüfen Sie die Größe nach jedem Import.** Die Seite Stock gibt die Größe und die Ausdehnung der Modelle an. Vergleichen Sie eine Bemaßung, die Sie kennen, zum Beispiel eine Platte mit 2 in, die 50.8 mm anzeigen sollte (oder 2.0000 in, wenn das Dokument in Zoll ist). Ein um den Faktor 25.4 abweichendes Ergebnis bedeutet, dass die Einheit der Datei nicht die angenommene war.
- **Das STEP facet budget (STEP-Facettenbudget)** ist die größte Anzahl von Dreiecken, die ein STEP-Import beim Tessellieren erzeugen darf (Feld auf der Modellseite; in Skripten das Argument `facetBudget` von `cam.import`). Es ist eine Qualitätsgrenze, keine Einheit, aber ein zu niedrig gesetztes Budget ergibt ein grobes Modell. Ein Wert außerhalb des zulässigen Bereichs wird abgelehnt, wobei die Meldung ihn beim Namen nennt, und das Budget wird nur dann mit dem Modell gespeichert, wenn es vom Standardwert abweicht.

## Werkzeuge, Werkzeugbibliotheken, Maschinen und Werkzeughalter

- Eine Datei einer **Werkzeugbibliothek** (`format: camcraft-tools`) hat auf oberster Ebene optional `units`. Die Leser akzeptieren nur `mm` (oder kein `units`) und lehnen alles andere ab ("lengths are mm" (Längen sind in mm)). Jede Zahl in der Datei ist in Millimetern angegeben, unabhängig von der Dokumenteinheit.
- Eine **Maschinendatei** (`.mch`) gibt ihre eigene Längeneinheit in `kinematics.default.units.length` an: `mm` oder `inch` / `inches`. Wenn sie Zoll angibt, multipliziert der Leser beim Laden jede Strecke und jede Strecke pro Minute mit 25.4; Verfahrwege, sicherer Rückzug und ähnliche Zahlen sind also in der Einheit der Datei angegeben und werden in Millimetern verwendet. Das Eigenschaftenblatt der Maschine zeigt die Zahlen so, wie die Datei sie angibt. `units.angle` ist Grad. Bei einer anderen Längeneinheit als mm oder Zoll wird die Datei abgelehnt.
- **Werkzeughalter und Spannvorrichtungen** sind Netze und folgen daher der Regel für Modelle: Die Zahlen im Netz sind Millimeter, sofern eine STEP-Datei nichts anderes angibt. Eine STEP-Datei, die keine Einheit angibt, wird dort abgelehnt. Längen, die an Werkzeug- und MCP-Befehle übergeben werden, sind in Millimetern, nicht in der Dokumenteinheit.

## Bezugssysteme und Koordinaten

1. **Bezugssystem des Modells.** Die Koordinaten der importierten Geometrie (in Millimetern, nach Anwendung der STEP-Einheit).
2. **Bezugssystem der Aufspannung.** Jede Aufspannung kann das Bauteil anders halten: Ihre Bauteilausrichtung ist die starre Transformation vom Bezugssystem des Modells in die Aufspannung und bestimmt, welche Fläche auf dem Maschinentisch liegt oder welche Kante entlang X verläuft. Rohteil, Werkstückkoordinatensystem und Spannvorrichtungen der Aufspannung werden in diesem Bezugssystem platziert.
3. **WCS (Werkstückkoordinatensystem).** Jede Aufspannung besitzt genau eines: einen Nullpunkt und Achsen. Die Auswahlen, die es festlegen (Nullpunkt und die Rollen X, Y, Z aus Features im Ansichtsfenster oder das Ankerraster), reihen alle denselben Befehl ein, der rückgängig gemacht werden kann. Höhen "from the work offset" (ab Werkstücknullpunkt) lesen dasselbe Werkstückkoordinatensystem.
4. **Wort für den Werkstücknullpunkt.** `G54` bis `G59` ist nur die Bezeichnung, die der Postprozessor für das Werkstückkoordinatensystem der Aufspannung schreibt. Wird sie geändert, bewegt sich nichts; sie wählt keinen gespeicherten Nullpunkt aus. Eine Aufspannung ohne Bezeichnung schreibt `G54`. Ein Programm in einer einzigen Datei, in dem zwei Aufspannungen dasselbe Wort mit unterschiedlichen Lagen ausgeben, wird abgelehnt, weil die CNC-Steuerung ein Register pro Wort hat.
5. **Bezugssystem der Maschine.** Die eigenen Koordinaten der CNC-Steuerung. Das Programm ist in Werkstückkoordinaten (WCS) geschrieben: Der Postprozessor subtrahiert den Nullpunkt des Werkstückkoordinatensystems von den Weltkoordinaten, und die CNC-Steuerung addiert zur Laufzeit ihren gespeicherten Wert von `G54` wieder. Der Maschinennullpunkt ist das, was Sie durch Antasten in der CNC-Steuerung festlegen.

Der Postprozessor überträgt die Verschiebung sowie einen um Z gedrehten Werkstücknullpunkt bei den Postprozessoren und Arbeitsgängen, die dies unterstützen (in XY eingerechnet oder als eigene Drehung der CNC-Steuerung). Ein gekippter Werkstücknullpunkt wird abgelehnt, wobei die Meldung ihn beim Namen nennt. Eine Drehung um Z wird auch dort abgelehnt, wo sie nicht verifiziert ist, zum Beispiel beim Antasten, beim Erodieren, beim Drehen, bei der Bearbeitung mit Rundachse, bei der Mehrachsbearbeitung und bei angestellter 3+2-Bearbeitung; verwenden Sie dort die Bauteilausrichtung der Aufspannung.

**Warum der Z-Nullpunkt wichtig ist.** Jedes vom Postprozessor ausgegebene Z bezieht sich auf den Ursprung des Werkstückkoordinatensystems. Liegt der Ursprung auf der Oberseite des Rohteils, wird eine Tiefe von 5 mm als `Z-5` ausgegeben; liegt er auf dem Maschinentisch, wird derselbe Schnitt als positives Z ausgegeben. Tasten Sie für die CNC-Steuerung an der Stelle an, an die Sie den Ursprung des Werkstückkoordinatensystems legen, sonst ist das Programm um die Differenz verschoben.

## Rohteil

Das Rohteil ist ein Quader, ein Zylinder oder ein aus dem Modell erzeugter Volumenkörper, der wie das Werkstückkoordinatensystem im Bezugssystem der Aufspannung platziert ist. Der Ursprung des Werkstückkoordinatensystems ist der Nullpunkt, von dem aus das Programm geschrieben wird, und das Rohteil ist nur das Material; keines von beiden legt das andere fest. Bei einem Quader oder Zylinder, der rechtwinklig zu den Achsen der Aufspannung ausgerichtet ist, bleibt beim Drehen des Bauteils das Aufmaß des Rohteils an jeder Seite erhalten, sodass oben oben bleibt. Eine zweite Aufspannung kann stattdessen das Material übernehmen, das die vorherige Aufspannung übrig lässt.

## Rundachsen und Drehmaschinen

- Winkel werden überall in Grad angegeben: in Maschinendateien, bei den Verfahrwegen der Rundachsen und in Programmwörtern.
- Der Vektor `axis` einer Rundachse gibt ihre Richtung an, und das Vorzeichen des Vektors ist ihr Drehsinn: `[1, 0, 0]` bedeutet, dass ein positives A das Werkzeug relativ zum Bauteil nach der Rechte-Hand-Regel um +X dreht. Eine Maschine, die andersherum dreht, gibt `[-1, 0, 0]` an, und der Tormach-Postprozessor kehrt dafür das Vorzeichen seiner A-Wörter um.
- Postprozessoren für Drehmaschinen (Fanuc Lathe, Tormach lathe) verwenden X als **Durchmesser**: Das X-Wort ist der doppelte Radius ab der Spindelachse, in der Ebene G18 (ZX).

## Häufige Fehler

- Ein Schema oder Skript, das einem Agenten die falsche Einheit für den Versatz eines Werkzeughalters nennt, hätte den Werkzeughalter um den Faktor 25.4 falsch platziert: Zahlen in Tool- und MCP-Befehlen sind Millimeter, unabhängig davon, was das Dokument anzeigt.
- Eine STL- oder OBJ-Datei in Zoll, die ohne Größenprüfung importiert wurde (25.4-mal zu klein).
- Den Z-Nullpunkt von der falschen Stelle aus messen oder eine Aufspannung mit `G55` bezeichnen, obwohl `G55` der CNC-Steuerung nie durch Antasten gesetzt wurde.
- Die Zahlen einer Maschinendatei als Millimeter lesen, obwohl in der Datei `inch` steht.
- Ein X-Wort an der Drehmaschine als Radius lesen.
- Eine Zahl in einer Ablehnung in der falschen Einheit lesen: Prüfen Sie die Einheit, die die Meldung angibt.

Siehe auch [Aufspannungen](@/guide/set-up/setups.md) und [Postprozessor-Ausgabe](@/guide/check-and-post/posting.md).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
