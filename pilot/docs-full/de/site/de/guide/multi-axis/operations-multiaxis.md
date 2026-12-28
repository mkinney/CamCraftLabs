+++
title = "Mehrachsige Arbeitsgänge"
description = "Ein Abschnitt je mehrachsiger Art: wofür sie dient, ihre wichtigsten Einstellungen und Vorgaben, was sie auswählt, die Prüfungen auf Reichweite und Kollision und die Ablehnungen, denen Sie am wahrscheinlichsten begegnen."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Seite ist die Referenz für die Arten in der Gruppe **Multi-axis** des Menübands [Arbeitsgänge](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough und Multi-Axis Deburr. Zu den Registerkarten selbst und dazu, was ein Klick auswählt, siehe jene Seite; was eine Ablehnung im Allgemeinen bedeutet, siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md).

Längen sind in mm angegeben (Zoll in einem Zoll-Dokument), Vorschübe in mm/min (in/min), Winkel in Grad. Mit den folgenden Vorgaben beginnt ein neu erstellter Arbeitsgang: Vorschub 1200, Vorschub beim Eintauchen 300, Gleichlauffräsen ein, Sicherheitshöhe 25 über der Oberkante des Rohteils, Oberkante an der Oberkante des Modells, Unterkante an der Unterkante des Modells, Schnitttiefe 5, seitliche Zustellung 3 und Toleranz 0.05. Ein Arbeitsgang, dessen Typ geändert wurde, behält die Zahlen, die er schon hatte; bei einem Typwechsel von einem indexierten (3+2) Arbeitsgang entfällt dessen Schwenken.

Blau zeigt den Verfahrweg des Arbeitsgangs; gestricheltes Orange zeigt Anfahrt und Rückzug; Grau zeigt das Werkstück. Diese Schemazeichnungen sind keine erzeugten NC-Werkzeugbahnen und haben keinen Maßstab.

## Was alle mehrachsigen Arten gemeinsam haben

**Das Werkzeug.** Die nachstehenden Arten zum Schlichten und Schruppen verwenden einen Kugelkopffräser. Rotary Parallel, Rotary Flow und Rotary Guided nehmen auch einen flachen Schaftfräser oder einen Torusfräser an, aber für ein Programm mit einem davon kann der Postprozessor noch keine Ausgabe erzeugen (siehe [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) und [Rotary Guided](#rotary-guided)). Multi-Axis Deburr verwendet stattdessen einen Fasenfräser. Ein falsches Werkzeug wird abgelehnt, und die Meldung nennt es beim Namen.

**Die Werkzeugstellung: Voreilung, seitliches Schwenken und maximales Schwenken.** Jede Art hat auf ihrem Reiter Passes dieselben drei Winkel. Die Vorgaben sind 0 / 0 / 90, außer bei Multi-Axis Deburr, dessen maximales Schwenken bei 30 Grad beginnt:

| Einstellung | Was sie bewirkt |
|---|---|
| Tool lead angle (Voreilwinkel des Werkzeugs) | mit Vorzeichen, entlang des Vorschubs: Eine positive Voreilung neigt das Werkzeug mit dem Vorschub nach vorn, weg von der Flächennormalen (bei den Rundtisch-Arten weg von der radialen Richtung). Eine negative Voreilung neigt es nach hinten, sodass es dem Schnitt nachläuft: Das nennen Zerspaner eine Nacheilung |
| Side tilt angle (Winkel für seitliches Schwenken) | quer zum Vorschub: Ein positiver Wert neigt das Ende an der Arbeitsspindel nach rechts zur Vorschubrichtung, von der Arbeitsspindel aus gesehen; ein negativer Wert neigt es nach links |
| Max tilt (maximales Schwenken) | der Kegel, in dem sich die Arbeitsspindel von der Normalen weg öffnen darf; wo die Fläche mehr verlangt, wird die Neigung auf den Rand des Kegels gelegt |

Die Projektdatei und MCP behalten für das seitliche Schwenken den gespeicherten Namen `lag_deg`, sodass ältere Projekte und Skripte ihre Werte behalten. Multi-Axis Deburr ist anders: Seine Voreilung und **Tool lag angle** neigen beide entlang der Bewegung, und die Fahrt neigt sich um die Voreilung minus die Nacheilung ([Multi-Axis Deburr](#multi-axis-deburr)).

Der Mittelpunkt der Kugel bewegt sich nicht, wenn sich das Werkzeug neigt: Die Werkzeugstellung bestimmt, in welche Richtung die Arbeitsspindel zeigt, nicht, wo der Schnitt liegt. Die Arten mit Kugelwerkzeug prüfen ihre Schnitte gegen das Modell als überstrichene Kugel, innerhalb der Toleranz der Art. Multi-Axis Deburr prüft stattdessen seinen Kegel, den Schaft und den Werkzeughalter.

**Hinweise des Basisplans.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf und Multi-Axis Rough planen zuerst die Bearbeitungspunkte und stellen dann das Werkzeug darauf. Die gestellte Werkzeugbahn behält die Hinweise dieses Plans, an erster Stelle und in ihrer Reihenfolge, sodass ein Hinweis wie ein abgelehnter Abtastpunkt oder eine nicht geschnittene steile Flanke in der Statuszeile und am Arbeitsgang erscheint und beim Stellen des Werkzeugs nicht verloren geht.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour und Multi-Axis Rough; standardmäßig aus). Wo der Schaft des gestellten Werkzeugs das Bauteil berühren würde, schwenkt die Arbeitsspindel auf den nächstgelegenen freien Winkel innerhalb des Kegels des maximalen Schwenkens; die Positionen verschieben sich nie. Wo kein Winkel im Kegel frei ist, bricht die Erzeugung ab: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (der Schaft des Werkzeugs berührt das Bauteil bei Bewegung ... der Werkzeugbahn mit gestellter Werkzeugachse, und keine Werkzeugstellung innerhalb des Kegels des maximalen Schwenkens von ... Grad geht frei; vergrößern Sie den Kegel, kürzen Sie das Werkzeug oder schalten Sie die Schaftvermeidung aus). Ist der Schalter aus, wird ein berührender Schaft trotzdem von der Prüfung an der Sperre vor dem Postprozessor erkannt.

**Große Schwenkbewegungen der Werkzeugstellung erfolgen in der Luft.** Ein Stellungswechsel von mehr als 30 Grad zwischen Bewegungen unterhalb der Sicherheitsebene wird abgelehnt ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut"; abgelehnt, weil ein Stellungswechsel über diesem Grenzwert in der Luft erfolgt, nie im Schnitt); die Leerwege führen stattdessen Rückzug, Schwenken und Eintauchen aus.

**Die Maschine muss die Werkzeugstellung erreichen können.** Eine Bewegung mit Neigung braucht eine Maschine mit schwenkenden Drehachsen. Die Maschinenprüfung lehnt jede Bewegung, die die montierte Maschine nicht halten kann, ab und nennt sie beim Namen: "move ... tilts the tool; <machine> states no tilting rotary", "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". Eine Maschine, deren einzige Drehachse um X dreht (ein Rundtisch als 4. Achse), wird über diese eine Achse beurteilt: "<machine>'s only rotary, A about X, cannot reach that pose". Die eingebaute Maschine **Tilt-head 5-axis** kann die Werkzeugstellungen halten; die einfache VMC kann es nicht. Verwenden Sie daher für den Postprozessorlauf von Mehrachsbearbeitungen eine Maschine, die ihre Drehachsen angibt.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Beispielfälle**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Ansicht von Höhenlinien-Durchgängen mit geneigter Werkzeugachse.](../../../operation-paths.svg#Contour5D)

**Wofür:** Schlichten steiler Wände mit Höhenlinienringen, wobei sich das Werkzeug von der Wand weg neigt. Wählen Sie es statt der Höhenlinienbearbeitung von 3D Finish, wenn der Werkzeughalter oder der Schaft bei senkrechter Werkzeugstellung an einer tiefen Wand streifen würde.

**Auswahl:** keine; es legt Ringe um das gesamte Modell.

Es fährt nur die Außenseite des Modells ab. Wo sein Z-Band auf eine Innenwand trifft, die von oben offen ist (ein durchgehendes Fenster, eine Bohrung oder eine Tasche), würde es diese Wand ungeschnitten lassen. Deshalb lehnt es das Niveau ab und nennt es beim Namen, mit Z und dem X Y der Öffnung: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Verschieben Sie das Band (Top Z und Bottom Z) aus der Öffnung heraus, oder bearbeiten Sie die Innenwand mit einem 2D Contour oder einem 2D Pocket. Eine Öffnung, in die das Werkzeug nicht von oben einfahren kann (eine nur von unten offene Tasche), wird nicht abgelehnt.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe) / Top Z / Bottom Z | Top ist die Ebene des ersten Rings, Bottom die des letzten Niveaus |
| Höhen | Hop below clearance (Retract Z): Sprung unterhalb der Sicherheitshöhe (Rückzug Z) | aus |
| Durchgänge | Lead (Voreilung) / Side tilt (seitliches Schwenken) / Max tilt (maximales Schwenken) | 0 / 0 / 90 |
| Durchgänge | Avoid shank collisions (Kollisionen des Schafts vermeiden) | aus |
| Durchgänge | Cusp height (Rautiefe) | 0.05: Die Niveaus sinken um 2 x sqrt(Werkzeugradius x Rautiefe) |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) / Climb milling (Gleichlauffräsen) | 1200 / 300 / ein |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Beispielfälle**

Noch kein Katalogfall.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Ansicht paralleler Durchgänge auf der Fläche mit geneigter Werkzeugachse.](../../../operation-paths.svg#Parallel5D)

**Wofür:** zeilenweises Schlichten offener, flacher bis mäßig geneigter Bereiche mit geneigtem Werkzeug. Wählen Sie es statt der Parallelbearbeitung von 3D Finish, wenn ein Voreilwinkel die Kugel auf eher ebenen Bereichen von ihrem toten Zentrum fernhält.

**Auswahl:** keine; es deckt das gesamte Modell ab.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Durchgänge | Stepover (Zeilenabstand) | Auto: aus Rautiefe und Werkzeug nach dem Rautiefengesetz, multipliziert mit dem Kosinus der Neigung |
| Durchgänge | Lead (Voreilung) / Side tilt (seitliches Schwenken) / Max tilt (maximales Schwenken) | 0 / 0 / 90 |
| Durchgänge | Avoid shank collisions (Kollisionen des Schafts vermeiden) | aus |
| Durchgänge | Cusp height (Rautiefe) | 0.05 |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) / Climb milling (Gleichlauffräsen) | 1200 / 300 / ein |

Ein angegebener Zeilenabstand ist der Abstand auf ebenem Gelände; an einer Schräge folgt er dem Kosinus des Geländes.

5-Axis Parallel nimmt einen Startpunkt und einen Werkzeugaustrittspunkt an. Der Schnitt beginnt an der Ecke des Zeilenrasters, die dem Startpunkt am nächsten liegt. Der letzte Durchgang endet an der Ecke, die dem Werkzeugaustrittspunkt am nächsten liegt. Eine Auswahl, in deren Nähe keine Ecke liegt, wird abgelehnt und dabei beim Namen genannt.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Beispielfälle**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Ansicht von Durchgängen auf einer gekrümmten Fläche, die der Flächenrichtung folgen.](../../../operation-paths.svg#Flow5D)

**Wofür:** die Linien von 5-Axis Parallel, die jedoch der Richtung der geringsten Krümmung der Fläche folgen statt einem geraden Zeilenraster. Wählen Sie es auf verrundeten, geschwungenen Bereichen, wo gerade Linien den Verlauf kreuzen; ebene Bereiche werden in geraden Durchgängen geschnitten. Einstellungen und Vorgaben sind die von 5-Axis Parallel; die Richtung wird aus dem Modell gelesen, nicht eingestellt.

## Multi-Axis Contour

<!-- catalog:examples:start -->
**Beispielfälle**

Noch kein Katalogfall.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Ansicht eines geneigten Werkzeugs, das einer ausgewählten räumlichen Kette folgt.](../../../operation-paths.svg#MultiAxisContour)

**Wofür:** die Kugel entlang ausgewählter Modellkanten führen, wo immer diese liegen, mit geneigtem Werkzeug: eine Fase oder ein Nachfahren entlang einer 3D-Kante. Wählen Sie es statt 2D Trace, wenn die Kante nicht in einer Ebene liegt.

**Auswahl:** eine oder mehrere Kantenketten auf dem Reiter Geometry. Ein neuer Arbeitsgang schneidet nichts, bis Ketten ausgewählt sind: "multi-axis contour needs at least one picked edge chain of two distinct points".

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe) / Top Z / Bottom Z | das Bearbeitungsfenster; eine Kette außerhalb davon wird abgelehnt, nie beschnitten |
| Durchgänge | Lead (Voreilung) / Side tilt (seitliches Schwenken) / Max tilt (maximales Schwenken) | 0 / 0 / 90 |
| Durchgänge | Avoid shank collisions (Kollisionen des Schafts vermeiden) | aus |
| Durchgänge | Tolerance (Toleranz) | 0.05 (nur das Budget der Prüfung; es erzeugt nichts) |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) / Climb milling (Gleichlauffräsen) | 1200 / 300 / ein |

**Häufige Ablehnungen:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..."; "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick"; "multi-axis contour found no model to ride".

## Swarf

<!-- catalog:examples:start -->
**Beispielfälle**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Ansicht von Durchgängen entlang einer Regelflanke mit geneigtem Werkzeug.](../../../operation-paths.svg#Swarf)

**Wofür:** Schlichten von Regelflanken (Flächen, die in einer Richtung gerade sind, etwa eine Wand mit Formschräge) mit Durchgängen entlang der Erzeugenden. Wählen Sie es für Wände aus Regelflächen; doppelt gekrümmte Bereiche sind eine Aufgabe für 5-Axis Parallel.

**Auswahl:** keine; die Erzeugende wird aus dem Modell abgelesen.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe) / Top Z / Bottom Z | Top ist die Ebene der ersten Linie, Bottom die der letzten |
| Durchgänge | Stepover (Zeilenabstand) | Auto: nach dem Rautiefengesetz, quer zur Erzeugenden |
| Durchgänge | Lead (Voreilung) / Side tilt (seitliches Schwenken) / Max tilt (maximales Schwenken) | 0 / 0 / 90 |
| Durchgänge | Cusp height (Rautiefe) | 0.05 |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) / Climb milling (Gleichlauffräsen) | 1200 / 300 / ein |

![Unsicheres CamCraft-Beispiel für fünfachsiges Swarf mit roten Kollisions-Werkzeugbahnen entlang einer zylindrischen Schaufel](../../../images/guide/op-multiaxis-swarf.png)

**Unsicheres Beispiel — weder mit dem Postprozessor ausgeben noch bearbeiten.** In `examples/guide-multiaxis.camproj` hat `Swarf1` **1197 Warnungen zu Schafttreffern** (der Schaft oder der Werkzeughalter schneidet in Material ein), **19 Warnungen zu Treffern beim Schwenken** (die Werkzeugbaugruppe schneidet während eines Stellungswechsels in Material ein), **9 Warnungen zu Eilgängen im Rohteil** (Eilgangbewegungen fahren in verbliebenes Material) und **6 Warnungen zu Eilgängen im Bauteil** (das Werkzeug trifft bei einer Eilgangbewegung auf das Bauteil). Die roten Werkzeugbahnen zeigen diesen unsicheren Zustand; dies ist keine geprüfte Swarf-Vorlage. Der Postprozessor lehnt das Projekt ab und benennt diese Kollisionen. Diese Ablehnung ist richtig. Bevor Sie diese Aufspannung verwenden, entfernen Sie störendes Rohteilmaterial durch Schruppen und wählen Sie eine Werkzeugbaugruppe mit ausreichender Reichweite, um am Bauteil freizugehen. Korrigieren Sie die Voreilung oder das seitliche Schwenken, oder teilen Sie die Durchgänge und richten Sie sie neu aus, wo die Baugruppe an der Flanke nicht freigehen kann. Stellen Sie die Sicherheitshöhe und die Rückzugshöhe so ein, dass Eilgangbewegungen und Stellungswechsel frei vom verbliebenen Rohteil, vom Bauteil und von den Spannvorrichtungen erfolgen. Erzeugen Sie die Werkzeugbahn neu und überprüfen Sie vor dem Postprozessorlauf oder der Bearbeitung, dass der korrigierte Arbeitsgang keine Warnungen zu Schafttreffern, Eilgängen im Rohteil, Treffern beim Schwenken oder Konturverletzungen aufweist. Ein Programm mit gestellter Werkzeugachse, das die Rohteilsimulation als "not judged" meldet, hat damit keine Sicherheitsprüfung bestanden; siehe [Checks](@/guide/multi-axis/checks.md).

**Häufige Ablehnungen:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work"; "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work"; "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel"; "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel".

Jeder Anstieg beim Werkzeugaustritt unter einem liegenden Werkzeug wird mit einem exakten Abstand zum überstrichenen Werkzeugvolumen nachgewiesen. Ein Rückzug im Eilgang, der nicht senkrecht nach oben fahren kann, fährt zuerst entlang der Kontaktnormalen weg.

## Advanced Swarf

<!-- catalog:examples:start -->
**Beispielfälle**

Noch kein Katalogfall.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Ansicht aufeinanderfolgender grober und feiner Durchgänge entlang einer Regelflanke.](../../../operation-paths.svg#AdvancedSwarf)

**Für:** Swarf von grob nach fein. Jeder Schruppdurchgang lockert die Cusp height um das Vierfache und verdoppelt den Abstand; der letzte Durchgang führt den Schnitt auf die angegebene Cusp height aus. Wählen Sie es statt Swarf, wenn ein einziger Durchgang zu viel auf einmal abtragen würde.

Einstellungen wie bei Swarf, zusätzlich **Pass count** auf der Registerkarte Passes: 2 bei einem neuen Arbeitsgang, 1 bis 4 (das Bedienfeld begrenzt den Wert darauf). Ablehnungen wie bei Swarf.

## Rotary Contour

<!-- catalog:examples:start -->
**Beispielfälle**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Ansicht von Ringdurchgängen um die angepasste Rotationsachse.](../../../operation-paths.svg#RotaryContour)

**Für:** das Schlichten eines gedrehten Werkstücks in Ringen um seine Achse, wobei das Werkzeug ausgehend von der radialen Richtung ausgerichtet ist. Die Achse folgt der **Rotation axis** des Arbeitsgangs, sonst der montierten Maschine, sonst einer Anpassung an das Modell. Wählen Sie es für ein Bauteil, das auf seiner Achse steht; eine flach liegende Stange ist eine Aufgabe für Rotary Parallel. Die Symbole von Rotary Contour und Rotary Parallel in der Symbolleiste zeigen diesen Unterschied: eine aufrechte Z-Bauteilachse und eine waagerechte X-Bauteilachse.

**Auswahl:** keine.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe) / Top Z / Bottom Z | auf Stationen entlang der angepassten Achse abgebildet: Top dort, wo der Lauf beginnt, Bottom dort, wo er endet |
| Höhen | Clearance radius (Radius der Sicherheitshöhe) | aus; solange er eingeschaltet ist, legt der Radius die Eilgangbewegungen und die Leerwege fest, und bei Clearance Z (Sicherheitshöhe) bleibt ein Hinweis stehen. Halten Sie Clearance Z über dem Werkstück: Ein Wert darunter kann das Programm verändern. Top Z und Bottom Z bleiben: Sie sind Stationen entlang der Achse |
| Durchgänge | Lead (Voreilung) / Side tilt (seitliches Schwenken) / Max tilt (maximales Schwenken) | 0 / 0 / 90, ausgehend von der radialen Richtung |
| Durchgänge | Cusp height (Rautiefe) | 0.05: Die Stationen rücken nach dem Rautiefengesetz nach unten |
| Anfahrweg / Abfahrweg | Lead in/out (Anfahrweg/Abfahrweg) / Lead arc radius (Radius des Anfahrweg-Bogens) | Keiner: ein radiales Eintauchen und ein radiales Abheben (Tangential gibt einen Radius von 2 mm vor) |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) / Climb milling (Gleichlauffräsen) | 1200 / 300 / ein |

**Lead in / Lead out.** Ist **Lead in/out** auf **Tangential** gesetzt, läuft jeder Durchgang (bei Rotary Contour jeder Ring), in den ein radiales Eintauchen führt, entlang eines Halbkreises mit dem **Lead arc radius** auf das Bauteil, tangential zum Durchgang an dessen Anfang. Jeder Durchgang, den ein radiales Abheben verlässt, läuft entlang des gespiegelten Halbkreises ab. Der Kreis liegt in der Ebene aus Durchgang und Radialrichtung, daher endet das Eintauchen zwei Radien vom Bauteil entfernt. Das Werkzeug behält während des An- oder Abfahrens eine Stellung, sodass sich die Rundachse nicht dreht. Jeder Anfahrweg und Abfahrweg wird mit derselben Prüfung des Kugel-Sicherheitsabstands wie die Durchgänge gegen das Bauteil geprüft und muss unter dem Rückzugsradius bleiben. Mit einem **Stock to leave** bei Rotary Parallel liest die Prüfung die Kugel, den Schaft und den Werkzeughalter um diesen Betrag vergrößert, sodass auch ein Anfahrweg oder Abfahrweg das Aufmaß einhält. Bei Elementen unter **Do not touch** bei Rotary Parallel muss jeder Anfahrweg und Abfahrweg außerdem deren Sicherheitsabstand einhalten. Bei einem Werkzeug, das nicht über die Mitte schneidet, wird ein Anfahrweg, der in das Rohteil eintauchen würde, nicht geschrieben. Ein Anfahrweg oder Abfahrweg, der eine Prüfung nicht besteht, wird weggelassen: Dieser Durchgang behält sein Eintauchen oder Abheben, und ein Hinweis nennt den Durchgang und den Grund. Die Hinweise zählen auch die geschriebenen An- und Abfahrwege. Eine Verbindungsbewegung, die nicht radial ist, erhält keinen Anfahrweg und keinen Abfahrweg, zum Beispiel die axialen Verbindungsbewegungen eines stehenden Bauteils ohne radiale Höhen. Ein Radius, der keine Zahl über 0 ist, wird abgelehnt, und die Meldung nennt ihn beim Namen. Bei Rotary Parallel wird ein tangentialer An- oder Abfahrweg mit einem flachen Schaftfräser oder einem Torusfräser ebenfalls beim Namen abgelehnt ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none" (ein An- oder Abfahrweg je Durchgang ist für einen flachen Fräser oder Torusfräser noch nicht nachgewiesen; setzen Sie ihn auf none)), ebenso zusammen mit einer **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (der Bogen eines tangentialen An- oder Abfahrwegs ist gegen das Bauteil nachgewiesen, nicht gegen das Rohteil, das die Ebenen der Schnitttiefe stehen lassen; schalten Sie ihn aus oder lassen Sie die Schnitttiefe leer)): Schalten Sie die An- und Abfahrwege für die Schrupp-Ebenen aus oder lassen Sie die Schnitttiefe leer. **None** ist das Programm ohne An- und Abfahrwege, unverändert.

**Resolved rotation axis.** Auf der Registerkarte **Passes** zeigen Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow und Rotary Guided **Resolved rotation axis** mit ihrer Quelle (**Stated by operation**, **Stated by machine** oder **Fitted from model**), den **Axis point (setup frame)** und die **Axis direction**. Die Zeilen lesen den aktuellen Entwurf und verwenden denselben Resolver wie die Erzeugung. Sie zeigen **Unavailable**, wenn der Resolver keine Linie liefern kann.

**Häufige Ablehnungen:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (die Normalen des Modells haben keine gemeinsame Rotationsachse – ein gedrehtes Werkstück ist eine Drehtisch-Aufgabe; eine Freiformfläche mit den Fünf-Achs-Arten schlichten); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (jede Achse passt gleich gut zu diesem Modell – es ist ringsum gleich gekrümmt; gewölbte Bereiche sind eine Aufgabe für die Fünf-Achs-Kontur- oder -Parallelbearbeitung); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (die Achse des Werkstücks liegt flach auf dem Maschinentisch – eine liegende Stange wird mit Durchgängen entlang der Stange geschlichtet: Rotary Parallel).

**Ein Bauteil, das kein Rotationskörper ist.** Auf einer vorgegebenen Drehtisch-Linie (der eigenen Achse des Arbeitsgangs oder der der Maschine) schlichtet Rotary Contour ein ovales, gelapptes oder abgeflachtes Bauteil mit Ringen. An jeder axialen Station läuft die Kugel einmal um das Bauteil, wird entlang der radialen Richtung auf dieses abgesenkt, und die Prüfung der überstrichenen Kugel weist jede Bewegung nach. Ein Ring stoppt dort, wo die radial stehende Kugel nicht schlichten kann: an einer Fläche am Äquator der Kugel, an Bereichen, die dünner als die Kugel sind, oder wenn sich der angegebene Schaft oder Werkzeughalter innerhalb von 0.5 mm zum Bauteil befindet. Ein Hinweis nennt jede Art von Stopp mit ihren axialen Stationen und dem dort verbliebenen Rohteil. Die Verifikation meldet keinen fehlenden Durchgang, schlichten Sie dieses Rohteil daher mit einem anderen Arbeitsgang. Bei einem solchen Bauteil werden Voreilwinkel, seitliches Schwenken, ein radiales Band, gewählte Flächen und Do not touch-Elemente abgelehnt, und die Meldung nennt sie beim Namen. Jeder geschlossene Ring dreht A um eine ganze Umdrehung in dieselbe Richtung, sodass sich A Ring für Ring aufwickelt und der nächste Arbeitsgang dies wieder abwickelt. Das kostet Zykluszeit: Bei einer A-Geschwindigkeit von 360 Grad pro Minute dauert jeder Ring mindestens eine Minute. Der Hinweis des Programms gibt die Umdrehungen an.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Höhenzylinder der Drehtisch-Bearbeitungsarten

Eine Höhe, die ein Radius um die Rotationsachse ist, erscheint in der 3D-Ansicht als durchsichtiger Zylinder um diese Achse. Er hat die Farbe seiner Höhe (Clearance, Retract, Top, Bottom), einen Kreis an jedem Ende, Linien entlang seiner Länge, eine helle Füllung und ein Namensschild. Er beginnt kurz vor dem Rohteil und endet kurz danach. Ohne Rohteil erstreckt er sich über das Modell.

- Bei Rotary Contour, Rotary Parallel und Rotary Offset steht der Zylinder dort, wohin die **Werkzeugspitze** fährt. Eine Höhe ohne Radius ist ein Z-Wert und wird als flache Ebene dargestellt. Solange **Clearance radius** eingeschaltet ist, verwenden die Eilgangbewegungen diesen Radius und nicht das darüber auf der Seite stehende Clearance Z (Sicherheitshöhe).
- Bei Rotary Parallel mit **Stock to leave** liegen die Eilgangbewegungen und die Leerwege um das Aufmaß weiter außen als der Zylinder. Beispiel: Bei 0.5 mm Aufmaß hat ein Clearance-Zylinder (Sicherheitshöhe) bei 16.2 mm seine Eilgangbewegungen bei 16.7 mm.
- Bei Rotary Flow und Rotary Guided steht der Zylinder dort, wohin die **Kugelmitte** fährt. Das Namensschild und die Legende der Höhen zeigen "(ball center)" (Kugelmitte).
- Bei Rotary Contour und Rotary Parallel springen die Leerwege auf dem kleineren der beiden Radien. Wenn Sie dort Retract (Rückzugshöhe) über Clearance (Sicherheitshöhe) setzen, erscheint sein Zylinder beim Clearance-Radius.
- Der Zylinder folgt einem Wert, während Sie ihn bearbeiten. Die Legende der Höhen gibt den Wert mit einem "R" an.
- Ein Klick geht durch den Zylinder hindurch zum Bauteil. Der Zylinder verändert keine Werkzeugbahn.
- Wenn die Ansicht keinen Zylinder zeigt, kann die Achse oder der Radius nicht gelesen werden. Beispielsweise benötigt "Stock OD" (Außendurchmesser des Rohteils) ein Rohteil.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Beispielfälle**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Ansicht von Durchgängen entlang einer Stange an aufeinanderfolgenden Drehpositionen.](../../../operation-paths.svg#RotaryParallel)

**Für:** das Schlichten einer gedrehten Stange mit Durchgängen entlang ihrer angepassten Achse, über die Umdrehung verteilt. Wählen Sie es für eine Stange, die auf dem Maschinentisch liegt.

Einstellungen wie bei Rotary Contour (einschließlich des Hinweises zu **Clearance radius** (Radius der Sicherheitshöhe) auf der Registerkarte Heights), zusätzlich **Stepover** (Auto: nach dem Rautiefengesetz, über die Umdrehung; ein angegebener Wert ist der Abstand über die Umdrehung). Die Höhen werden als Radien um die Achse der Stange gelesen. Die 3D-Ansicht zeigt einen gesetzten Radius als durchsichtigen Zylinder (siehe [Höhenzylinder](#height-cylinders-of-the-rotary-kinds)).

**Das Werkzeug.** Ein Kugelkopffräser, ein flacher Schaftfräser oder ein Torusfräser. Die beiden letzten folgen den Durchgängen der Kugel, wobei jeder Punkt so weit nach außen verschoben wird, bis der echte Fräser auf dem Bauteil aufliegt.

> Ein Programm mit einem flachen Schaftfräser oder einem Torusfräser als Werkzeug **kann noch nicht über den Postprozessor ausgegeben werden**. Die Prüfung findet eine Konturverletzung durch den echten Fräser, misst aber nicht das Rohteil, das der Fräser stehen lässt, daher wird die Ausgabe über den Postprozessor abgelehnt. Verwenden Sie für ein Bauteil, bei dem Sie den Schnitt wirklich ausführen wollen, einen Kugelkopffräser.

Mit diesen beiden Werkzeugen lehnt der Arbeitsgang Folgendes ab und nennt es beim Namen:

- ein Bauteil, das nicht rund ist;
- ein Aufmaß;
- **Do not touch**-Elemente;
- einen Voreil- oder Nacheilwinkel;
- gewählte Flächen;
- eine radiale obere oder untere Höhe;
- Rohteil, das über ein Ende des Modells hinausgeht;
- ein Werkzeug, das in seiner Mitte nicht schneidet, an Stellen, an denen es ein Eintauchen über eine Rampe benötigen würde.

**Stock to leave** auf der Registerkarte Passes (mm, standardmäßig 0) lässt wie bei Rotary Flow ein radiales Aufmaß auf dem Bauteil stehen (siehe dort [Aufmaß](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Schnitttiefe bei Rotary Parallel

**Stepdown (radial)** auf der Registerkarte Passes (mm, standardmäßig leer) führt das Schruppen der Stange in Stufen mit denselben Durchgängen aus, die sie auch schlichten, wie bei Rotary Flow (siehe [Schnitttiefe bei Rotary Flow](#stepdown-on-rotary-flow) zu den Stufen, dem übersprungenen Luftschnitt, den Zylindern für die Leerwege und **Max passes**). Was abweicht:

- Die Durchgänge werden einmal geplant, mit dem **Stock to leave** des Arbeitsgangs. Jede Stufe hält diese Durchgänge außerhalb ihres eigenen Zylinders um die Rotationsachse, sodass jede Stufe das Raster der Schlichtbearbeitung ist, angehoben dort, wo das Bauteil innerhalb des Zylinders liegt.
- Beim Überspringen von Luftschnitt wird das Rohteil als der Zylinder um das Rohteil der Aufspannung gelesen, nicht Position für Position. Daher wird über einer abgesetzten Stange mehr Luftschnitt im Vorschub gefahren als bei Rotary Flow, niemals weniger. Mit einem Voreil- oder Nacheilwinkel werden die Bewegungen, deren Schnitt die darüberliegende Stufe bereits ausgeführt hat, erneut im Vorschub gefahren.
- Jede Stufe taucht in jeden Abschnitt, in dem sie einen Schnitt ausführt, entlang des Radius ein. Eine Schnitttiefe benötigt daher eine über die Mitte schneidende Kugel: Ein Werkzeug, das über eine Rampe eintauchen muss, wird abgelehnt, und die Meldung nennt es beim Namen.
- Die Stufenfolge liest ihre Oberkante vom Rohteil der Aufspannung und ihre Unterkante vom Bauteil. Ein angegebenes radiales **Top** oder **Bottom** auf der Registerkarte Heights wird abgelehnt, und die Meldung nennt es beim Namen; das Z-Band (Top und Bottom von Part Z) begrenzt weiterhin die Durchgänge entlang der Stange. Gewählte Flächen halten den Schnitt jeder Stufe über der Auswahl.
- **Do not touch**-Elemente werden nur von dem einen Durchgang freigehalten. Eine Schnitttiefe mit einem solchen Element wird abgelehnt, und die Meldung nennt es beim Namen: Entfernen Sie die Elemente oder lassen Sie die Schnitttiefe leer. Ein Bauteil, das kein Rotationskörper ist (die Wrap-Durchgänge), lässt ebenfalls keine Schnitttiefe zu.
- Jede Stufe wird mit der geplanten Kugel gegen das Bauteil geprüft. Neben einer Wand, die quer zum Radius weist (die Seite einer Passfedernut), wird eine Stufe, die in die Wand hinein zurückweichen müsste, abgelehnt, und die Meldung nennt sie beim Namen; ihr Schnitt wird niemals ausgeführt.
- Bleibt das Feld leer, ergibt sich dasselbe Programm wie bisher, und die Projektdatei schreibt die Schlüssel nicht. Setzen Sie über MCP `stepdown` und `max_passes` in den `params` von `add_operation` oder `edit_operation`. Eine Schnitttiefe, die nicht über 0 liegt, ein Max passes unter 1 oder ein Max passes ohne Schnitttiefe wird abgelehnt, wenn Sie den Wert anwenden oder die Datei öffnen.

**Häufige Ablehnungen:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (das Werkstück steht auf seiner Achse; Durchgänge entlang einer stehenden Stange sind deren Ringe: Rotary Contour); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (Rotary Parallel liest seine Höhe als Radius um die Achse der Stange; der Wert liegt nicht über dem Radius des Werkstücks, erhöhen Sie ihn); "Rotary Parallel: a stepdown needs the setup's stock ..." (eine Schnitttiefe braucht das Rohteil der Aufspannung); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (eine Schnitttiefe liest ihre Oberkante aus dem Radius des Rohteils und ihre Unterkante aus dem Bauteil); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (eine Schnitttiefe taucht in jeden Abschnitt entlang des Radius ein und braucht eine über die Mitte schneidende Kugel); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (es sind N Ebenen nötig, aber die maximale Zahl der Durchgänge ist M; erhöhen Sie max passes oder die Schnitttiefe); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (eine Schnitttiefe wird nicht gegen Elemente unter "Do not touch" geprüft; entfernen Sie diese in diesem Arbeitsgang, oder lassen Sie die Schnitttiefe leer); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (eine Schnitttiefe erzeugt radiale Schnitte in Ebenen an einem Bauteil, das sich um seine Achse dreht, und dieses Bauteil ist nicht durch Rotieren entstanden); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes begrenzt die Ebenen der Schnitttiefe; setzen Sie stepdown, oder leeren Sie max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (mit einem flachen Schaftfräser ist ein An- oder Abfahrweg je Durchgang, dessen Bewegungen nach dem Aufsetzen hinzugefügt und für eine Kugel nachgewiesen werden, für einen flachen Fräser oder Torusfräser noch nicht nachgewiesen; setzen Sie ihn auf none) (dasselbe mit "a bull-nose tool" (einem Torusfräser)); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (der Bogen eines tangentialen An- oder Abfahrwegs ist gegen das Bauteil nachgewiesen, nicht gegen das Rohteil, das die Ebenen der Schnitttiefe stehen lassen; schalten Sie ihn aus oder lassen Sie die Schnitttiefe leer).

**Do not touch** unter **Geometry > Boundary** schützt Modellflächen oder Kantenketten, wie bei 3D Finish (siehe [Rotary Guided](#rotary-guided) dazu, wie die Durchgänge an ihnen anhalten).

## Rotary Offset

<!-- catalog:examples:start -->
**Beispielfälle**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Ansicht von Schruppdurchgängen, die um ein gedrehtes Werkstück herumlaufen.](../../../operation-paths.svg#RotaryOffset)

**Zweck:** Schruppen einer gedrehten Stange durch Umwickeln: Jede Ebene schält eine radiale Zustellung von der Außenhaut ab, wobei die Durchgänge um die Stange verteilt sind. Wählen Sie diesen Arbeitsgang, um vor Rotary Contour oder Rotary Parallel zu schruppen.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe) / Top Z / Bottom Z | Stationen entlang der angepassten Achse; die Höhenstaffel lässt nur zwischen ihnen schruppen |
| Höhen | Clearance radius (Radius der Sicherheitshöhe) | aus; solange er eingeschaltet ist, ist die Zeile Clearance Z ausgeblendet: Rotary Offset liest Clearance Z nicht, und dessen Wert kehrt zurück, wenn der Radius ausgeschaltet ist. Top Z bleibt: Es ist eine Station entlang der Achse |
| Höhen | Stepdown (radial) (Schnitttiefe (radial)) | 5 |
| Durchgänge | Stepover (Zeilenabstand) | 3, als abgewickelte Bogenlänge um die Stange |
| Durchgänge | Stock to leave (Aufmaß) | 0 |
| Durchgänge | Strategy (Strategie) | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Durchgänge | Lead (Voreilung) / Side tilt (seitliches Schwenken) / Max tilt (maximales Schwenken) | 0 / 0 / 90 |
| Durchgänge | Tolerance (Toleranz) | 0.05 (das Budget der Prüfung) |
| Anfahrweg / Abfahrweg | Entry (Eintauchen) | Plunge (Eintauchen), radial nach unten (auch Ramp (Rampe), Helix, Arc (Bogen)) |
| Anfahrweg / Abfahrweg | Level end (Ebenenende) | Gerades Abheben (auch Bogen) |

**Eintauchen und Ebenenende.** Ist **Entry** auf **Plunge** gesetzt, beginnt jede Ebene mit einem radialen Abtauchen in das Rohteil. **Ramp** und **Helix** führen entlang des Schnitts oder um eine Bohrung herum in jede Ebene hinab. Der Rampenwinkel und der Helixwinkel sind wahre Winkel an der Werkzeugspitze, beim Radius der jeweiligen Ebene, nicht auf dem abgewickelten Blatt. Daher ist kein Teil eines Eintauchens steiler als der eingestellte Winkel (der Kugelmittelpunkt, weiter außen, verläuft flacher). Eine über ihre Steigung festgelegte Helix behält diesen Abstieg pro Umdrehung bei. Eine Ramp ohne eigenen Winkel verläuft im Zickzack mit dem Rampenwinkel von Ebene zu Ebene. Ist **Entry** auf **Plunge** gesetzt, wird nichts abgebildet: Eine Keep down-Verbindung zwischen Ebenen, die entlang eines Rings rampenförmig verläuft, behält ihren Rampenwinkel von Ebene zu Ebene so, wie er auf dem abgewickelten Blatt gemessen wird. Ist **Level end** auf **Arc** gesetzt, endet jede Ebene statt mit einem geraden Abheben mit einem Viertelbogen, der entlang ihres letzten Schnitts ansteigt. Sein Radius ist der Bogenradius oder, wenn kein Bogenradius gesetzt ist, der Werkzeugdurchmesser.

Jede Eintauchbewegung und jeder Abfahrweg muss in den Bereich passen, den die Ebene freigeräumt hat, unterhalb des Clearance radius (Radius der Sicherheitshöhe) liegen und im Programm mit den Werkzeuglagen frei vom Bauteil bleiben. Wo eines davon nicht passt, behält diese Ebene das direkte radiale Eintauchen (Plunge) bzw. das gerade Abheben. Die Statuszeile benennt die Ebene nach ihrem Radius und nennt den Grund, zum Beispiel "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead" (Ebene, Abfahrweg: Der Platz für den Bogen ist blockiert, stattdessen gerades Abheben). Kommt eine Eintauchbewegung oder ein Abfahrweg im Programm mit den Werkzeuglagen dem Bauteil zu nahe (mit der Kugel oder mit dem Werkzeug darüber entlang seiner Lage, geneigt durch eine etwaige Voreilung oder ein seitliches Schwenken: mit seinen Schneiden, seinem Schaft und seinem Werkzeughalter mit ihren jeweiligen Durchmessern oder mit dem gezeichneten Hals und dem modellierten Körper des Werkzeughalters, sofern vorhanden), verwendet jede Ebene das direkte radiale Eintauchen (Plunge) und das gerade Abheben, und die Statuszeile nennt den Grund. Dieses Programm wird auf dieselbe Weise geprüft; fällt auch diese Prüfung negativ aus, wird der Arbeitsgang mit beiden Gründen abgelehnt. **Level end: Arc** ist nur bei Rotary Offset verfügbar. Über MCP ist es der Arbeitsgangparameter `links.approach.level_exit_arc` (`true` für den Bogen). Die Projektdatei schreibt diesen Schlüssel nur, wenn der Bogen eingeschaltet ist.

Ist **Strategy** auf **Zigzag** gesetzt, schlichtet jede Ebene ihre Wände mit einem abschließenden Ring. Das entfernt die Restgrate zwischen den Zeilenenden an Abflachungen und anderen Wänden, die senkrecht zu den Zeilen stehen. Ein Ring, der um die volle Umdrehung läuft, überspringt die doppelten Kanten der Naht, sodass er dieselbe Nahtlinie nicht zweimal schneidet. Eine Begrenzung, die nicht über die Naht läuft, schließt normal. Prüfen Sie die erzeugte Werkzeugbahn; an den unten beschriebenen Ablehnungen bei Adaptive wegen der Naht ändert dies nichts.

Die Abwicklung öffnet das Bauteil entlang einer Naht. Wo kein Nahtwinkel an den Features des Bauteils vorbeiführt, zum Beispiel bei einer Stufentrommel aus einer STEP-Datei mit einer in ihre Außenhaut gewickelten Tasche, führt die Abwicklung den Schnitt ihrer Naht gerade durch ein glattes Band der Außenhaut oder einer Stirnseite, in der Mitte des breitesten solchen Bandes, abseits aller Features. Nur wo ein Feature ganz herumläuft, sodass jeder Winkel darauf trifft, wird das Bauteil abgelehnt.

**Häufige Ablehnungen:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (die Rundtisch-Abwicklung braucht einen geschlossenen Volumenkörper, aber das Netz ist offen: Kanten begrenzen nur eine Facette, also ein Loch in der Außenhaut); "at every angle the seam could take (a feature all the way round), ..." (bei jedem Winkel, den die Naht einnehmen könnte, weil ein Feature ganz herumläuft); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (ein nicht gedrehtes Feature, etwa eine Abflachung, eine Passfedernut oder eine Querbohrung, kreuzt die Naht der Rundtisch-Abwicklung); "the wrapped work has no radial extent to rough" (das abgewickelte Werkstück hat keine radiale Ausdehnung zum Schruppen); "the height window leaves no station of the work to rough" (das Höhenfenster lässt keine Station des Werkstücks zum Schruppen übrig).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Beispielfälle**

Noch kein Katalogfall.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Ansicht von Flow-Durchgängen, die auf einem gedrehten Rotor zwischen zwei ausgewählten schraubenförmigen Kanten überblenden.](../../../operation-paths.svg#RotaryFlow)

**Zweck:** Schlichten eines schraubenförmigen Bandes an einem gedrehten Bauteil, etwa der Flanke eines Schraubenrotors oder einer spiralförmigen Nut, auf einem kontinuierlichen 4-Achs-Rundtisch. Die Durchgänge blenden von einer ausgewählten Führungskante zur nächsten über, sodass jeder Durchgang der Helix folgt. Wählen Sie diesen Arbeitsgang, wenn Ringe (Rotary Contour) oder gerade Durchgänge (Rotary Parallel) das Band in einem ungünstigen Winkel kreuzen.

**Auswahl:** eine oder mehrere Kantenketten auf der Registerkarte Geometry: die Kanten des Bandes. Es gibt weder Top Z noch Bottom Z: Die ausgewählten Ketten begrenzen das Band. Die ausgewählten Ketten werden als ein geordneter Satz gelesen:

- Zwei Ketten bearbeiten ein Band zwischen sich.
- Drei oder mehr Ketten bearbeiten je ein Band für jedes benachbarte Paar. Eine gemeinsame Begrenzungskette wird einmal geschnitten, nicht zweimal.
- Eine einzelne schraubenförmige Kette bearbeitet die volle Umdrehung: Ihre zweite Kante ist der nächste Umlauf derselben Kette.
- Eine Kette, die entgegen ihrer Partnerkette verläuft, wird rückwärts durchlaufen, und die Hinweise geben das an. Sie müssen eine Auswahl nicht umkehren.

Rotary Flow lehnt einen Führungssatz ab, in dem sich zwei beliebige Führungsketten treffen oder kreuzen, nicht nur benachbarte. Die Ablehnung nennt die beiden Führungen und den Kreuzungspunkt.

**Rotation axis.** Die Achse wird vorgegeben, nicht nur angepasst: die eigene Achse des Arbeitsgangs, sonst die Rundtischachse der Maschine durch den Werkstücknullpunkt. Ist keines von beiden vorhanden, wird die Achse wie bei Rotary Contour an das Modell angepasst.

Eine vorgegebene Achse erfordert keine Rotationsform. Ein auf Gehrung geschnittener Zylinder (ein Ende senkrecht, das andere schräg geschnitten), ein Schraubenrotor, ein ovales oder mehrbogiges Bauteil und ein Teil mit D-Abflachung übernehmen die vorgegebene Linie, sei es die eigene Achse des Arbeitsgangs oder die Rundtischlinie der Maschine. Die Bewertung liest die vorgegebene Linie selbst und niemals eine Neuanpassung. Liegt eine vertrauenswürdige Anpassung des Bauteils auf derselben Linie, wird die vorgegebene Linie akzeptiert. Liegt eine vertrauenswürdige Anpassung auf einer anderen Linie, wird der Arbeitsgang mit einer Meldung abgelehnt, die die eigene angepasste Achse des Bauteils nennt und Sie auffordert, das Bauteil auszurichten; die vorgegebene Linie wird nie stillschweigend überschrieben. Ein Bauteil ohne vertrauenswürdige Rotationsform (eine Freiform) übernimmt die erste vorgegebene Linie. Bei einem Bauteil, das ein Rotationskörper mit wenigen Features am Ende ist, etwa der schrägen Endebene, toleriert die Prüfschwelle die Minderheit der abweichenden Flächen. Die Kugel erreicht die Täler eines mehrbogigen Bauteils, und die Prüfung mit der überstrichenen Kugel weist weiterhin jede ausgegebene Bewegung gegen jede Facette nach. Die anderen Rotary-Arten lehnen ein Bauteil, das keine Rotationsform ist, weiterhin ab.

**Den Schnitt von der Werkzeugspitze fernhalten.** An seiner Spitze dreht ein Kugelkopffräser mit fast keiner Schnittgeschwindigkeit, daher reibt er, statt zu schneiden. Diese Zeile auf der Registerkarte Passes verlegt den Schnitt weg von der Mittellinie des Werkzeugs, mit einer von zwei Methoden, die dieselbe Aufgabe erfüllen. Wählen Sie eine in der zugehörigen Auswahlliste; darunter werden nur die Zeilen dieser Methode angezeigt, mit einer Zeile, die sagt, was sie an der Maschine bewirkt:

- **Off** (der Standard): Das Werkzeug steht über der Achse und führt den Schnitt auf seiner Mittellinie aus.
- **Tilt the tool** (das Werkzeug schwenken): die Zeilen **Tool lead angle**, **Side tilt angle** und **Max tilt**. Das Werkzeug neigt sich um die Winkel von der Radialrichtung weg; **Max tilt** ist der Kegel, den die Neigung öffnen darf, und begrenzt sonst nichts. Auf einer Maschine mit zwei Rundachsen bewegen sich beide, um die Neigung zu halten. Auf einer Maschine mit einer Rundachse (einem 4-Achs-Drehtisch) dreht der Voreilwinkel das Werkzeug um diese Rundachse und neigt es zu der Seite, zu der sich der jeweilige Durchgang um die Achse dreht; ein Durchgang, der entlang der Achse läuft oder in beide Richtungen dreht (eine S-förmige Führung), wird beim Generieren abgelehnt, und die Meldung nennt dies beim Namen, ebenso ein seitliches Schwenken, das das Werkzeug zur Drehachse hin neigt. Auf einem Dreh-Fräszentrum, dessen einzige Rundachse die C-Achse der Hauptspindel ist, hält der C-Wert jeder Bewegung das angetriebene Werkzeug auf seiner radialen Position, daher wird jedes Schwenken beim Generieren abgelehnt, und die Meldung nennt dies beim Namen. Das Werkzeug nimmt die geneigte Stellung des Durchgangs in der Luft, oberhalb des Bauteils, ein und taucht von dort in dieser Stellung nach unten zum Bauteil ein.
- **Shift the tool** (das Werkzeug versetzen): die Zeile **Lateral shift**. Das Werkzeug bleibt aufrecht in der Radialrichtung, und die Kugel steht um diesen Betrag neben der Achse, sodass der Schnitt mit ihrer Seite erfolgt und nicht mit ihrer Spitze: Ein positiver Wert liegt vorne (Maschine -Y, bei einer A-Achse um +X), ein negativer Wert hinten. Die Höhen geben weiterhin nur den radialen Abstand an. Eine Verschiebung braucht eine vorgegebene Achse (die eigene des Arbeitsgangs oder die der Maschine: Rundtisch oder andere Rundachse); bei einer angepassten Achse wird sie abgelehnt, weil eine angepasste Achse weder vorne noch hinten hat. Eine Verschiebung, die so groß ist, dass die Kugel das Bauteil nicht erreicht, wird abgelehnt, und die Meldung nennt sie beim Namen.

Ein Wechsel der Methode in der Auswahlliste ändert keinen Wert: Die alte Methode bleibt im Programm, bis Sie einen Wert der neuen setzen, und dann wird sie zurückgestellt. **Off** setzt beide Methoden auf 0; solange die Seite beim Arbeitsgang bleibt, holt die erneute Wahl einer Methode ihre Werte zurück. Ein Projekt, das sowohl ein Schwenken als auch eine Verschiebung angibt (gespeichert, bevor sich beide gegenseitig ausschlossen, oder über MCP gesetzt), zeigt die Auswahl als zu korrigieren an, mit geöffneten Zeilen beider Methoden, und das Generieren lehnt es ab: "Rotary Flow: lead/side tilt and shift both set; pick one" (Voreilung oder seitliches Schwenken und Verschiebung sind beide gesetzt; wählen Sie eines). Setzen Sie eines davon auf 0, oder wählen Sie die Methode, die Sie behalten wollen.

**Das Werkzeug.** Ein Kugelkopffräser, ein flacher Schaftfräser oder ein Torusfräser. Die beiden letzten folgen den Durchgängen der Kugel in Rotary Flow: Jeder Punkt wird entlang der Werkzeugachse nach außen verschoben, bis der reale Fräser auf dem Bauteil aufliegt. Auf einer ebenen Fläche steht das Werkzeug rechtwinklig zur Ebene, wie die Stellung der Kugel, und überquert sie in einer Bewegung.

> Ein Programm mit einem flachen Schaftfräser oder einem Torusfräser als Werkzeug **kann noch nicht über den Postprozessor ausgegeben werden**. Die Prüfung findet eine Konturverletzung durch den echten Fräser, misst aber nicht das Rohteil, das der Fräser stehen lässt, daher wird die Ausgabe über den Postprozessor abgelehnt. Verwenden Sie für ein Bauteil, bei dem Sie den Schnitt wirklich ausführen wollen, einen Kugelkopffräser.

Mit diesen beiden Werkzeugen lehnt der Arbeitsgang Folgendes ab und nennt es beim Namen:

- ein Aufmaß;
- eine Schnitttiefe;
- ein An- oder Abfahrweg je Durchgang: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (ein An- oder Abfahrweg je Durchgang, dessen Bewegungen für eine Kugel geplant und nachgewiesen werden, ist für einen flachen Fräser oder Torusfräser noch nicht nachgewiesen; setzen Sie ihn auf none);
- einen Voreil- oder Nacheilwinkel;
- eine seitliche Verschiebung;
- die Arten **Spiral** und **Spiral lap** der Verbindungsbewegung (verwenden Sie **Lift**).

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance radius (Radius der Sicherheitshöhe) | 25 über der Oberseite des Rohteils, gelesen als Radius des Kugelmittelpunkts um die Achse; wird als [Zylinder](#height-cylinders-of-the-rotary-kinds) angezeigt |
| Höhen | Retract radius (Rückzugsradius) | aus: Leerwege auf dem Clearance radius (Radius der Sicherheitshöhe) |
| Durchgänge | Rotation axis (Drehachse) | folgt der Maschine |
| Durchgänge | Den Schnitt von der Werkzeugspitze fernhalten | Off: die Kugel steht über der Achse |
| Durchgänge | Stock to leave (Aufmaß) | 0: die Kugel läuft auf dem Bauteil |
| Durchgänge | Stepdown (radial) (Schnitttiefe (radial)) | Ein Durchgang: die ganze Tiefe in einer Stufe (siehe [Schnitttiefe bei Rotary Flow](#stepdown-on-rotary-flow)) |
| Durchgänge | Max passes (max. Durchgänge) | Keine Obergrenze; wird angezeigt, sobald eine Schnitttiefe gesetzt ist |
| Durchgänge | Stepover (Zeilenabstand) | Auto: nach dem Gesetz der Rautiefe; ein angegebener Wert ist der Abstand am äußersten Radius des Bands |
| Durchgänge | Link style (Art der Leerwege) | Lift |
| Durchgänge | Lead (Voreilung) / side tilt (seitliches Schwenken) / max tilt (maximales Schwenken) (Tilt) | 0 / 0 / 90 |
| Durchgänge | Lateral shift (Seitlicher Versatz) (Shift) | 0 |
| Durchgänge | Cusp height (Rautiefe) | 0.05: die zulässige Rautiefe zwischen den Durchgängen |
| Anfahrweg / Abfahrweg | Tangentialer An- und Abfahrweg | aus: das radiale Eintauchen auf jeden Durchgang und das radiale Abheben davon; ein: ein Radius in mm (2 beim Aktivieren) |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) / Climb milling (Gleichlauffräsen) | 1200 / 300 / ein |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Aufmaß bei den Arten mit Kugel und Drehtisch

**Stock to leave** im Reiter Passes (mm, standardmäßig 0) lässt Material auf dem Bauteil für einen späteren Durchgang stehen. Das gilt gleichermaßen für Rotary Flow, Rotary Guided und Rotary Parallel. Der Kugelmittelpunkt steht um diesen Betrag weiter vom Bauteil ab, entlang der Flächennormalen: Der Arbeitsgang plant eine Kugel mit dem Radius `r + stock to leave` auf dem Bauteil. Die Stopps am steilen Ende, die Stopps am dünnen Ende und die Schutzprüfungen der überstrichenen Kugel werden für diese größere Kugel berechnet, sodass jede Bewegung das Aufmaß einhält. Das NC-Programm gibt weiterhin die Spitze der realen Kugel an.

- Verwenden Sie es zum Schruppen oder Vorschlichten mit einer großen Kugel und führen Sie dann das Schlichten mit derselben Art und einer kleineren Kugel bei 0 aus.
- Verify beurteilt das Programm gegen das um das Aufmaß vergrößerte Bauteil. Das Aufmaß wird nicht als Restmaterial gemeldet. Eine Kugel, die in das Aufmaß eindringt, ist eine Konturverletzung. Die Rautiefe zwischen den Durchgängen wird für die reale Kugel auf der vergrößerten Fläche gemessen, sodass die Rautiefe diejenige ist, die die reale Kugel hinterlässt.
- Die Grenze für den Zeilenabstand ist die der realen Kugel. Ein Zeilenabstand, der bei 0 für die reale Kugel zu groß ist, wird auch mit einem Aufmaß abgelehnt.
- 0 ergibt dasselbe Programm wie zuvor, und die Projektdatei schreibt den Schlüssel nicht.
- Ein negativer Wert wird abgelehnt, wenn Sie ihn anwenden oder die Datei öffnen. Ein Wert, der so groß ist, dass die vergrößerte Kugel keine endliche Größe hat, wird beim Generieren abgelehnt.
- Die Notes geben das Aufmaß an.
- Die Radien für Sicherheitshöhe und Rückzug sind Radien des Kugelmittelpunkts und ändern sich daher nicht. Bei Rotary Parallel sind sie Radien der Werkzeugspitze: Die Eilgangbewegungen und die Leerwege liegen dann um das Aufmaß weiter außen.
- Bei Rotary Parallel begrenzt ein angegebenes radiales Band den Schnitt: Die Durchgänge bleiben mit dem Aufmaß zwischen den angegebenen Werten Top R und Bottom R. Kann ein Durchgang nicht im Band bleiben, wird der Arbeitsgang abgelehnt und die Bewegung genannt. Bei Rotary Guided ist das Band in Radien des Kugelmittelpunkts angegeben, sodass das Aufmaß es nicht ändert.
- Der nächste Arbeitsgang wird gegen das deklarierte Rohteil beurteilt, nicht gegen das Rohteil, das der Durchgang mit Aufmaß hinterlassen hat. Das ist sicher, aber der nächste Arbeitsgang kann einen Leerweg oder einen Werkzeughalter in Rohteilmaterial melden, das bereits abgetragen ist.

<a id="stepdown-on-rotary-flow"></a>

### Schnitttiefe bei Rotary Flow

**Stepdown (radial)** im Reiter Passes (mm, standardmäßig leer) führt das Schruppen des Bands in Stufen mit demselben Flow-Muster aus, das auch das Schlichten übernimmt. Jede Stufe ist das Muster zum Schlichten, außerhalb eines Zylinders um die Drehachse gehalten:

- Der Zylinder der ersten Stufe liegt eine Schnitttiefe innerhalb des Außenradius des Rohteils der Aufspannung. Jede weitere Stufe hält eine Schnitttiefe weiter innen. Die letzte Stufe ist das Muster zum Schlichten selbst, mit dem eigenen **Stock to leave** des Arbeitsgangs (oder auf dem Bauteil, wenn dieses 0 ist).
- Wo das Bauteil innerhalb des Zylinders einer Stufe liegt, läuft diese Stufe auf dem Zylinder. Wo das Bauteil darüber hinausragt, läuft die Stufe auf dem Bauteil. An jeder Position nimmt also keine Stufe im Schnitt mehr als eine Schnitttiefe unterhalb der darüberliegenden Stufe ab, radial gemessen. Das gilt in einer Nut, die für die oberen Stufen zu schmal ist, ebenso wie am offenen Durchmesser.
- Jede Stufe wird gegen das um das Aufmaß vergrößerte Bauteil geprüft, nach derselben Regel wie beim Aufmaß. Verify trägt das Rohteil Bewegung für Bewegung ab, sodass der Schaft und der Werkzeughalter jeder Stufe gegen das Rohteil geprüft werden, das die vorherigen Stufen hinterlassen haben.
- **Luftschnitte werden übersprungen.** Eine Bewegung, bei der das ganze Werkzeug außerhalb des Rohteils bleibt, wird nicht im Vorschub gefahren. Eine Bewegung, deren Schnitt eine darüberliegende Stufe bereits ausgeführt hat, wird ebenfalls nicht erneut im Vorschub gefahren. Bei der Leerwegart **Lift** wird der Durchgang in Abschnitten gefahren, die tatsächlich einen Schnitt ausführen. Zwischen zwei Abschnitten fährt das Werkzeug im Rückzug auf den Leerweg-Zylinder, dann folgen Teilen und Eintauchen, wie zwischen zwei Durchgängen. Eine Stufe ohne Schnitt entfällt.
  - Das Rohteil wird rund um die Achse Position für Position gelesen: Eine abgesetzte Stange oder eine Stange, in der ein früheres Schruppen eine Nut oder eine Abflachung hinterlassen hat, wird so gelesen, wie sie ist, nicht als der sie umgebende Zylinder. Jede Facette des Rohteil-Netzes zählt mit ihrer äußersten Ecke, weil das Netz einer runden Stange ein Sehnenpolygon ist und die reale Stange an den Ecken steht. So zählen die ebenen Seiten eines Vierkant- oder Sechskant-Rohlings über ihre eigene Breite mit dem Wert an ihren Ecken.
  - Die Prüfung liest das ganze Werkzeug entlang der Bewegung: die Kugel, die Schneiden, den Schaft und den Werkzeughalter (wie die Werkzeugbibliothek sie angibt; nichts oberhalb des Werkzeughalters). Bei einer Voreilung oder einem seitlichen Schwenken neigt sich das Werkzeug aus der radialen Richtung, und eine Bewegung über einen niedrigen Absatz kann die Schneiden oder den Schaft trotzdem in einen hohen Absatz daneben führen. Bei einer solchen Bewegung wird der Schnitt ausgeführt.
  - Ohne Voreilung und ohne seitliches Schwenken gehört eine Bewegung bereits der darüberliegenden Stufe, wenn ihre beiden Kugelmittelpunkte außerhalb des Zylinders jener Stufe liegen. Bei einer Voreilung oder einem seitlichen Schwenken hängt die Lage vom Verfahrweg ab, sodass eine Bewegung nur dann als die der darüberliegenden Stufe zählt, wenn eine darüberliegende Stufe genau dieselbe Bewegung ausgeführt hat: dieselben Werkzeugspitzen und dieselben Werkzeuglagen.
  - Das Netz des Rohteils muss geschlossen sein. Ist es das nicht, liest die Schnitttiefe den Zylinder um das Rohteil, und die Notes weisen darauf hin.
  - Was die früheren Arbeitsgänge zum Fräsen derselben Aufspannung abgetragen haben, ist ebenfalls Luftschnitt: ein indexiertes (3+2) Schruppen, ein Schruppen mit Drehtisch oder ein 3-Achs-Schruppen, mit einem Vollschaftfräser (Schaftfräser), Torusfräser oder Kugelkopffräser. Die Notes geben an, wie viele Arbeitsgänge gelesen wurden. Es zählt nur, was diese Werkzeuge sicher im Schnitt abgetragen haben, einige hundertstel Millimeter innerhalb ihrer Werkzeugbahnen. Im Zweifel wird der Schnitt der Bewegung ausgeführt.
  - Ein Werkzeug wird anhand seiner Zahlenwerte gelesen (Durchmesser, Eckenradius, Span-Nutlänge), nicht anhand einer gezeichneten Fräserform.
  - Bearbeitungszyklen für Bohrungen, Drehen, Wendeplattenwerkzeuge, unterdrückte Arbeitsgänge, Mitglieder eines Muster-Ordners und Werkzeugbahnen mit Korrektur in der CNC-Steuerung werden nicht gelesen. Ein Arbeitsgang, der noch nicht generiert ist, wird ebenfalls nicht gelesen. Eine Schnitttiefe in einem Muster-Ordner liest keinen früheren Arbeitsgang.
  - Es wird nichts gelesen, wenn das Programm die CNC-Steuerung die Werkzeugbahn glätten oder verschleifen lässt: **Smoothing** eingeschaltet in den Postprozessor-Optionen der aktiven Aufspannung oder der eigenen Aufspannung der Schnitttiefe (unabhängig von der Art des früheren Arbeitsgangs); Fanuc mit AI-Konturregelung; LinuxCNC mit der Werkzeugbahn-Steuerung G64 P (dessen Standard); Tormach PathPilot, Mach3, Mach4 und TinyG, deren Programmköpfe immer G64 schreiben; eine Postprozessor-Skriptdatei oder ein hier nicht genannter Postprozessor oder eine bearbeitete Kopie eines mitgelieferten Postprozessors. Verwenden Sie LinuxCNC mit der Werkzeugbahn-Steuerung G61 oder einen Postprozessor, der kein Wort zum Verschleifen schreibt, damit die Schnitttiefe die früheren Schnitte liest.
  - Ein Postprozessor oder Postprozessor-Optionen, die Sie erst bei der Ausgabe wählen (`cam.post` eines Skripts oder `--cps` und `--post-option` auf der Befehlszeile), werden dann geprüft. Wenn sie die Werkzeugbahn verschleifen und die Schnitttiefe frühere Schnitte gelesen hat, wird der Postprozessor-Lauf abgelehnt und die Meldung nennt die Schnitttiefe. Wählen Sie diesen Postprozessor und diese Optionen für die Aufspannung und erzeugen Sie die Schnitttiefe neu: Sie fährt dann auch diesen Luftschnitt.
  - Kein Schnitt vor einem Messtaster-Arbeitsgang, der einen Werkstücknullpunkt setzt, wird gelesen: Der Messtaster-Arbeitsgang verschiebt das Koordinatensystem. Ein unterdrückter Messtaster-Arbeitsgang wird nicht ausgegeben und verschiebt nichts.
  - Werkzeuglängenkorrektur und Verschleißkorrektur sowie die Glättung, die die CNC-Steuerung nach ihren eigenen Einstellungen anwendet, gelten als vom Bediener eingestellt, wie bei jedem anderen Arbeitsgang. Bei einer CNC-Steuerung, die standardmäßig glättet (zum Beispiel eine Haas, bei der G187 standardmäßig aktiv ist, oder eine Fanuc, deren AI-Konturregelung über einen Parameter eingestellt ist), schalten Sie dies aus, oder verwenden Sie keine Schnitttiefe hinter früheren Arbeitsgängen.
  - Luftschnitt, der tiefer liegt, als die Spannuten des Kugelfräsers reichen, wird nicht übersprungen.
  - Wenn sich ein früherer Arbeitsgang ändert, im Programm verschoben oder unterdrückt wird oder wenn sich der Postprozessor, seine Optionen oder **Smoothing** ändern, ist die Schnitttiefe veraltet: Erzeugen Sie sie neu.
  - Wenn die früheren Arbeitsgänge nichts zum Schnitt übrig gelassen haben, wird die Schnitttiefe so geplant, als hätten sie nichts geschnitten, und die Notes weisen darauf hin.
- Die Leerweg- und Sicherheitsabstandszylinder werden bei Bedarf angehoben, damit die Kugel das Rohteil nicht berührt. Die Notes geben an, wann dies der Fall ist.
- **Max passes** begrenzt die Anzahl der Stufen. Ein Rohteil, das mehr Stufen benötigt, wird abgelehnt und nie in weniger Stufen geschnitten. Der Wert kann nur zusammen mit einer Schnitttiefe gesetzt werden: Wird die Schnitttiefe wieder auf einen Durchgang zurückgestellt, wird er gelöscht.
- Die Notes geben die Schnitttiefe, die Stufen und ihre Zylinder, die auf jeder Stufe übersprungenen Bewegungen und jede entfallene Stufe an.
- Ein leeres Feld ergibt dasselbe Programm wie zuvor, und die Projektdatei schreibt die Schlüssel nicht. Über MCP setzen Sie `stepdown` und `max_passes` in den `params` von `add_operation` oder `edit_operation`.
- **Bei einem Spiral-Verbindungsstil** ist jede Stufe die gesamte Spirale, die außerhalb des Zylinders der Stufe gehalten wird, und das Werkzeug hebt innerhalb einer Stufe nicht ab. Die letzte Stufe ist die Spirale der Schlichtbearbeitung selbst. Zwischen zwei Stufen fährt das Werkzeug auf den Sicherheitsabstandszylinder zurück, führt das Teilen aus und führt mit dem Eintauchvorschub das Eintauchen aus.
  - Luftschnitt wird nur vor dem ersten Schnitt einer Stufe und nach ihrem letzten Schnitt übersprungen. Dazwischen bleibt das Werkzeug mit Schnittvorschub unten, auch dort, wo die darüberliegende Stufe den Bereich bereits fertig bearbeitet hat. Die Notes geben an, wie viele Bewegungen jeder Stufe und wie viele Millimeter mit Vorschub gefahren werden, ohne dass noch Rohteilmaterial vorhanden ist.
  - **Lift** überspringt diesen Luftschnitt, führt aber an jeder Lücke einen Rückzug und ein erneutes Eintauchen aus. Bei einem Rundstab in einem runden Rohling gibt es wenig oder nichts zu überspringen, und die Spirale ergibt das kürzere Programm. Bei einem Oval oder einer Abflachung in einem runden Rohling haben die tiefen Stufen nur in einem Teil jeder Umdrehung einen Schnitt, und die Spirale fährt den Rest der Umdrehung mit Vorschub ab.
  - Jede Stufe dreht die Rundtischachse in dieselbe Richtung, sodass der Achswinkel von Stufe zu Stufe weiter wächst.
  - Wo die Spirale radial an einer Wand hinabtaucht, etwa in eine Ringnut, taucht jede Stufe an derselben Stelle tiefer ein als die darüberliegende, und eine tiefer stehende Kugel überstreicht einen größeren Winkel. Dort kann die Seite der Kugel auf mehr als eine Schnitttiefe an Rohteilmaterial treffen, in einem dünnen Streifen entlang der Wand, und ihr Kern auf etwas mehr. An einer 3-mm-Nut, geschnitten mit einer 2.5-mm-Kugel bei 1 mm Schnitttiefe, haben wir mit **Spiral** bis zu 1.06 mm am Kern und 2.56 mm an der Seite gemessen und mit **Spiral lap** 1.13 mm und 2.68 mm. Jede Stufe, die hinabtaucht, erzeugt eine Warnung: Der Arbeitsgang zeigt **Review**, seine Seite und die Issues-Liste nennen die Stufe, und die Ausgabe durch den Postprozessor wird nicht angehalten. Die Warnung liest nur die Werkzeugbahn, nicht das Rohteil neben der Eintauchstelle, und ist daher vorsichtig: Sie kann eine Stufe nennen, deren Seite innerhalb einer Schnitttiefe bleibt. Verwenden Sie **Lift**, wo diese Belastung wichtig ist: Dessen Durchgänge tauchen nicht hinab.
- Eine Schnitttiefe benötigt das Rohteil der Aufspannung. Eine Schnitttiefe, die nicht über 0 liegt, ein Max passes unter 1 oder ein Max passes ohne Schnitttiefe wird abgelehnt, wenn Sie den Wert übernehmen oder die Datei öffnen.

**Grenzen der Schnitttiefe.**

- Die Stufen führen nur im Band einen Schnitt aus. Rohteilmaterial neben einem Band, das nicht das ganze Teil umschließt, bleibt in voller Höhe stehen. Der Schaft oder die Werkzeugaufnahme einer tiefen Stufe kann an diese Wand stoßen. Verify meldet dann eine Kollision von Schaft oder Werkzeugaufnahme und blockiert den Postprozessor. Verwenden Sie ein Band, das das Rohteil abdeckt, eine längere Schneidenlänge, oder führen Sie zuerst ein Schruppen des übrigen Rohteils durch.
- Die Schnitttiefe begrenzt die radiale Tiefe jeder Stufe. An einer Wand, die quer zum Durchgang geneigt ist, macht die Kugel auch einen seitlichen Schnitt, wie bei jedem Durchgang der Schlichtbearbeitung. Die Schnittlast wird nicht geprüft.
- Ein Voreilwinkel oder ein seitliches Schwenken, das der Durchgang der Schlichtbearbeitung nicht nachweisen kann, wird auf jeder Stufe abgelehnt, und die Meldung nennt es beim Namen.

**Link style.** **Lift**, die Voreinstellung, führt bei jedem Durchgang einen Rückzug auf den Leerwegzylinder aus und versetzt dann seitlich. **Spiral** hält das Werkzeug im Schnitt. Bei einem vollen Band, dessen beide Kanten geschlossene Schleifen sind, die sich innerhalb des Zeilenabstands treffen, ist das Band eine einzige durchgehende Spirale: Sie fährt an der ersten Kante ein, dreht nur in eine Richtung, rückt je Umdrehung um einen Zeilenabstand vor und verlässt das Band an der zweiten Kante. Es gibt keine Nahtstelle, keine Verbindungsbewegung und kein Zurückwickeln auf dem langen Weg, sodass an einer Naht kein schmaler Streifen ungeschnitten bleibt. Bei einem offenen Kantenpaar fährt **Spiral** in jeder Runde eine Rampe um einen Zeilenabstand quer über die Bandfläche; wo die Fläche diese Überquerung nicht als sicher nachweisen kann, steht dort der **Lift**-Sprung. **Spiral lap** behält dieses Muster aus Runde und Rampe bei, auch bei einem vollen Band. Wenn das Band auf einer C-Achse mit begrenztem Verfahrweg dreht, werden beide Spiralstile abgelehnt, und die Meldung nennt sie beim Namen: Sie haben keinen Rückzug in der Verbindungsbewegung, bei dem die C-Achse zurückgewickelt werden könnte. Verwenden Sie dort **Lift** oder eine Maschine, deren C-Achse unbegrenzt dreht.

**Tangential lead.** Die Registerkarte Lead in / Lead out hat denselben Anfahrweg wie Rotary Guided. Bei eingeschaltetem Anfahrweg führt das Werkzeug nicht mehr ein gerades Eintauchen auf den Anfang jedes Durchgangs aus und hebt nicht mehr gerade von dessen Ende ab, wo diese Spuren auf dem fertigen Band zurückbleiben würden. Es fährt auf einem Halbkreis mit dem angegebenen Radius ein, der tangential in der Fahrtrichtung in den Durchgang übergeht, und fährt auf dem gespiegelten Halbkreis ab. Der Kreis liegt in der Ebene aus dem Durchgang und der radialen Richtung von der Achse, und das Werkzeug behält darin seine Stellung bei: Der Rundtisch dreht während eines Anfahr- oder Abfahrwegs nicht. Bei einem Voreil- oder Nacheilwinkel oder einem seitlichen Versatz behält der Anfahrweg auch diese Stellung bei. Ein Anfahr- oder Abfahrweg wird überall verwendet, wo das Werkzeug abhebt: auf den ersten Durchgang, zwischen Durchgängen mit der Verbindung **Lift**, zwischen Bändern und vom letzten Durchgang weg. Eine **Spiral**-Verbindung, die im Schnitt bleibt, erhält keinen Anfahrweg: Die Spirale bekommt einen Anfahrweg auf sie und einen Abfahrweg von ihr weg. Wo eine **Spiral**-Verbindung auf den **Lift**-Sprung zurückfällt, erhält dieser Sprung den Anfahr- und Abfahrweg. Jeder Anfahr- und Abfahrweg wird geprüft, bevor er geschrieben wird, wie bei Rotary Guided: Er muss unter dem Rückzugsradius (oder dem Sicherheitsabstandsradius) bleiben, und kein Teil des Werkzeugs – die Kugel, die Spannut, der Schaft und die Werkzeugaufnahme, jeweils mit eigenem Durchmesser und eigenem flachem Ende – darf das Bauteil irgendwo beim Eintauchen oder Abheben, auf dem Halbkreis oder beim Drehen eines geneigten Werkzeugs in der Luft berühren. Die Anfahr- und Abfahrwege werden gegen das Modell geprüft, nicht gegen das Rohteil. Ein Anfahr- oder Abfahrweg, der die Prüfung nicht besteht, wird weggelassen: Dieser Durchgang behält sein Eintauchen oder Abheben, und die Hinweise nennen den Durchgang (Durchgang 3 von Band 1) und den Grund. Der letzte Hinweis zählt die geschriebenen Anfahr- und Abfahrwege. Ein Radius, der nicht über 0 liegt, wird abgelehnt, und die Meldung nennt ihn beim Namen. Der Anfahrweg kann noch nicht mit einer **Stepdown** oder einem **Stock to leave** über 0 kombiniert werden: Beides wird abgelehnt, und die Meldung nennt es beim Namen ("the tangential lead is not proved on a stepdown level" (der tangentiale Anfahrweg ist auf einer Stufe der Schnitttiefe nicht nachgewiesen), "... with a stock to leave" (... mit einem Aufmaß)), weil der Anfahrweg einer Stufe noch nicht gegen das Rohteilmaterial geprüft wird, das die darüberliegende Stufe stehen lässt, und ein Anfahrweg mit Aufmaß noch nicht durchgängig durch den Arbeitsgang nachgewiesen ist. Schalten Sie den Anfahrweg für diese Durchgänge aus.

**Häufige Ablehnungen:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (mindestens eine Führungskette muss gewählt sein: eine schraubenförmige Kante für eine volle Umdrehung oder die beiden Kanten, die das Band begrenzen); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (die Bänder zwischen den Ketten laufen in entgegengesetzte Richtungen; die Führungsketten in der Reihenfolge der Bänder entlang der Fläche wählen); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (die Sicherheitshöhe wird als Radius des Kugelmittelpunkts um die angegebene Achse gelesen; diese Höhe vergrößern); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (als Werkzeug ist ein Kugelkopffräser, ein flacher Schaftfräser oder ein Torusfräser erforderlich); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (mit einem flachen Schaftfräser ist dies für einen flachen Fräser oder Torusfräser noch nicht nachgewiesen); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (eine Bewegung dreht das Werkzeug auf einer Werkzeugbahn, der die Achsbuchstaben der Steuerung nicht folgen; lassen Sie das Bauteil sich um X drehen, oder verwenden Sie einen Kugelkopffräser) (ein flacher Fräser oder Torusfräser an einem Bauteil, das sich um Y dreht, wo eine Drehung des Werkzeugs `B` durch 180 Grad umschlagen ließe); "Rotary Flow: a stepdown needs the setup's stock ..." (eine Schnitttiefe benötigt das Rohteil der Aufspannung); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (es sind N Ebenen erforderlich, aber die maximale Anzahl der Durchgänge ist M; diese Anzahl oder die Schnitttiefe erhöhen); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes begrenzt die Ebenen der Schnitttiefe; stepdown setzen oder max_passes löschen); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (eine Ebene der Schnitttiefe kann die Spirale hier nicht außerhalb ihrer Bodenfläche halten, weil die Kurve die Drehachse kreuzt; die Art Lift der Verbindungsbewegung verwenden oder die Schnitttiefe leer lassen).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Beispielfälle**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Ansicht von Durchgängen, die der Länge nach über eine gedrehte Stange laufen, jeder so gebogen wie die gewählte Führungskante, die ihn lenkt.](../../../operation-paths.svg#RotaryGuided)

**Zweck:** Schlichtbearbeitung eines verdrehten oder genuteten Bauteils auf einem kontinuierlichen 4-Achs-Drehtisch, etwa eines Spiralbohrer-Rohlings, einer verdrehten Stange oder einer Schraube mit veränderlicher Steigung, mit Durchgängen, die der Länge nach über das Bauteil laufen. Jeder Durchgang folgt dem Drall der gewählten Führungen, sodass das Werkzeug entlang der Nuten schneidet und nicht quer zu ihnen. Wählen Sie diese Bearbeitung, wenn die geraden Durchgänge von Rotary Parallel den Drall in einem ungünstigen Winkel kreuzen oder wenn die Drallrichtung entlang des Bauteils wechselt.

**Auswahl:** eine oder mehrere Kantenketten auf der Registerkarte Geometry: die Führungen. Eine Führung ist eine Kante, die am Bauteil entlangläuft, in einer Richtung entlang der Achse, in die auch die Durchgänge laufen: eine Nutkante, eine Knickkante oder eine Nahtkante entlang der Stange. Wählen Sie keine Stirnschleife und keinen Rand, der um das Bauteil herumläuft. Rotary Flow verwendet solche als Seiten seines Bandes, eine Führung können sie aber nicht sein: Sie kehren entlang der Achse um, und Rotary Guided lehnt eine solche Führung ab und nennt sie dabei beim Namen. Die erste Zeile der Gruppe Selection auf der Registerkarte Geometry sagt dies, und ihr Tooltip nennt die vollständige Regel.

Ketten mit einem gemeinsamen Ende werden zu einer Führung verbunden, und die Registerkarte Geometry benennt sie **Guide 1**, **Guide 2** und so weiter: Ctrl+click (Cmd+click unter macOS) fügt das nächste Stück einer Nahtkante hinzu. Eine Fläche oder ein Punkt wird abgelehnt. Eine tangentiale Nahtkante eines STEP-Modells (wo eine Verrundung auf eine Wand trifft) kann nur gewählt werden, wenn das Modell seine B-rep-Flächentabelle hat. Leuchtet die Nahtkante nicht auf, importieren Sie das Modell erneut.

**Die Führungen lenken; sie begrenzen nicht.** Anders als bei Rotary Flow markieren die Führungen nicht die Ränder des Bereichs. Die Durchgänge decken das ganze Bauteil ab, rundherum und von Ende zu Ende entlang der Achse. Zwischen zwei Führungen geht der Drall jedes Durchgangs fließend von einer Führung zur nächsten über. Um nur einen Teil der Länge zu bearbeiten, geben Sie ein **Axial window** an.

- Jeder Durchgang läuft in einer Richtung entlang der Achse und schneidet stets gleich im Gleichlauffräsen (oder Gegenlauffräsen). Zwischen den Durchgängen hebt das Werkzeug auf den Rückzugsradius (oder den Radius der Sicherheitshöhe) ab und kehrt zur Startseite zurück.
- Wo die Drallrichtung wechselt, folgen die Durchgänge ihr, und die A-Achse kehrt dort um; die Hinweise geben an, an welcher Station.
- Eine Führung, die entlang der Achse umkehrt (zum Beispiel eine Stirnschleife), wird abgelehnt und dabei beim Namen genannt: Ein Durchgang kann ihr nicht von Ende zu Ende folgen. Eine Führung, die entlang der Achse kürzer als ein Kugeldurchmesser ist (ein senkrecht zur Achse stehender Stirnrand hat entlang der Achse keine Ausdehnung), wird ebenfalls abgelehnt. Beide Ablehnungen sagen, was stattdessen zu wählen ist.

**Rotation axis.** Wie bei Rotary Flow: die eigene angegebene Achse des Arbeitsgangs, sonst die Drehtischachse der Maschine durch den Werkstücknullpunkt, sonst die an das Modell angepasste Achse. Ein **Lateral shift** erfordert eine angegebene Achse.

**Den Schnitt von der Werkzeugspitze fernhalten.** Dieselbe Zeile wie bei [Rotary Flow](#rotary-flow), wobei **Tilt the tool** gesperrt ist: Diese Art hat noch kein Schwenken des Werkzeugs, und eine in einem Projekt angegebene Voreilung oder ein seitliches Schwenken wird beim Generieren abgelehnt (die Auswahl zeigt dann Tilt, mit geöffneten Zeilen, damit sie auf 0 gesetzt werden können). **Shift the tool** öffnet **Lateral shift**.

**Do not touch.** Wählen Sie auf der Registerkarte Geometry unter **Boundary** die Option **Pick protected**, wählen Sie die Flächen oder Kantenketten, von denen das Werkzeug fernbleiben muss (eine fertig bearbeitete Fläche, eine Bezugsfläche, das eingespannte Ende), wählen Sie **Done**, stellen Sie **Clearance** ein und wählen Sie **Apply**. Ein Durchgang, der die Kugel, die Spannuten oder den Schaft näher als den Sicherheitsabstand an ein geschütztes Element heranbringen würde, stoppt davor, hebt auf den Rückzugsradius ab und beginnt danach wieder. Die Hinweise nennen jedes geschützte Element und wie viele Abschnitte daran gestoppt haben. Auch der Leerweg über das Element wird geprüft: Ist der Rückzugsradius so klein, dass das Abheben, die Querbewegung oder das Eintauchen näher als den Sicherheitsabstand herankommt, wird der Arbeitsgang mit "raise the retract" (den Rückzug erhöhen) abgelehnt; erhöhen Sie **Retract** (und **Clearance**) oder verringern Sie den Sicherheitsabstand. Anschließend wird jede Bewegung mit dem ganzen Werkzeug, einschließlich Werkzeughalter, gegen die geschützten Elemente geprüft; eine Bewegung, die noch zu nahe kommt, wird abgelehnt und dabei beim Namen genannt und kann nicht durch den Postprozessor ausgegeben werden. Die Drehachse und die Führungen lesen weiterhin das ganze Modell. Mit einem **Stock to leave** bleibt das Werkzeug um den Sicherheitsabstand plus das Aufmaß von einem geschützten Element entfernt, wie bei den anderen Arten. Rotary Parallel arbeitet genauso.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance radius (Radius der Sicherheitshöhe) | 25 über der Oberseite des Rohteils, gelesen als Radius des Kugelmittelpunkts um die Achse; wird als [Zylinder](#height-cylinders-of-the-rotary-kinds) angezeigt |
| Höhen | Retract radius (Rückzugsradius) | aus: Leerwege auf dem Clearance radius (Radius der Sicherheitshöhe) |
| Durchgänge | Rotation axis (Drehachse) | folgt der Maschine |
| Durchgänge | Den Schnitt von der Werkzeugspitze fernhalten | Off; Shift the tool öffnet **Lateral shift** (0). Tilt the tool kann nicht gewählt werden: noch kein Schwenken des Werkzeugs bei dieser Art |
| Durchgänge | Stock to leave (Aufmaß) | 0: Die Kugel läuft auf dem Bauteil (wie bei [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Durchgänge | Stepdown (radial) (Schnitttiefe (radial)) | Ein Durchgang: die ganze Tiefe in einer Ebene (siehe [Schnitttiefe bei Rotary Guided](#stepdown-on-rotary-guided)) |
| Durchgänge | Max passes (max. Durchgänge) | Keine Obergrenze; wird angezeigt, sobald eine Schnitttiefe gesetzt ist |
| Durchgänge | Stepover (Zeilenabstand) | Auto: nach dem Rautiefengesetz; ein angegebener Wert ist der größte Abstand zwischen den Kugelmittelpunkten benachbarter Durchgänge, an jeder Station (die Durchgänge sind ungleichmäßig verteilt) |
| Durchgänge | Cusp height (Rautiefe) | 0.05: die zulässige Rautiefe zwischen den Durchgängen |
| Durchgänge | Axiales Fenster | aus: das ganze Bauteil entlang der Achse; von und bis in mm entlang der Achse ab dem Ursprung des Werkstücknullpunkts |
| Anfahrweg / Abfahrweg | Tangentialer An- und Abfahrweg | aus: das radiale Eintauchen auf jeden Durchgang und das radiale Abheben davon; ein: ein Radius in mm (2 beim Aktivieren) |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) / Climb milling (Gleichlauffräsen) | 1200 / 300 / ein |

**Das Werkzeug.** Ein Kugelkopffräser, ein flacher Schaftfräser oder ein Torusfräser. Der flache Schaftfräser und der Torusfräser folgen den Durchgängen der Kugel, wobei jeder Punkt entlang seiner radialen Linie nach außen verschoben wird, bis der reale Fräser (seine flache Stirnfläche, sein Rand oder sein Eckenradius) auf dem Bauteil aufliegt. Jede Bewegung zwischen zwei solchen Punkten wird mit dem realen Fräser geprüft und, wo nötig, in kürzere Stücke geschnitten. Wo ein Durchgang bei festgehaltenem Drehtisch eine ebene Stelle überquert, werden die Stücke auf einer Linie wieder zusammengefügt, sodass der Durchgang eine lange Bewegung bleibt. Ein Torusfräser, dessen Span-Nutlänge kürzer als sein Eckenradius ist, wird abgelehnt, und die Meldung nennt ihn beim Namen: Die Prüfung kann den Eckenradius eines solchen Werkzeugs bei einem Durchgang, der sich dreht, nicht lesen.

> Ein Programm mit einem flachen Schaftfräser oder einem Torusfräser als Werkzeug **kann noch nicht über den Postprozessor ausgegeben werden**. Die Prüfung findet eine Konturverletzung durch den echten Fräser, misst aber nicht das Rohteil, das der Fräser stehen lässt, daher wird die Ausgabe über den Postprozessor abgelehnt. Verwenden Sie für ein Bauteil, bei dem Sie den Schnitt wirklich ausführen wollen, einen Kugelkopffräser.

Mit einem flachen Schaftfräser oder einem Torusfräser als Werkzeug lehnt der Arbeitsgang Folgendes ab und nennt es dabei beim Namen:

- eine seitliche Verschiebung;
- ein Aufmaß;
- eine Schnitttiefe oder ein Wert für Max passes (maximale Anzahl der Durchgänge);
- den tangentialen Anfahrweg;
- **Do not touch**-Elemente;
- Rohteil, das über ein Ende des Modells hinausgeht, außer wenn das axiale Fenster mindestens um den Werkzeugdurchmesser plus die Toleranz vor diesem Ende endet;
- einen Voreilwinkel oder einen Winkel für das seitliche Schwenken (bei dieser Art für jedes Werkzeug abgelehnt).

Das Werkzeug steht auf der radialen Linie von der Achse aus. Voreilwinkel und seitliches Schwenken sind bei dieser Art noch nicht verfügbar; ein Projekt, das sie angibt, wird abgelehnt, wobei sie beim Namen genannt werden, und die Registerkarte Passes zeigt dann die beiden Winkel an, damit Sie sie auf 0 setzen können.

**Tangential lead.** Bei eingeschaltetem Anfahrweg taucht das Werkzeug nicht mehr senkrecht nach unten auf den Anfang jedes Durchgangs ein und hebt nicht mehr gerade von dessen Ende ab, wo solche Marken auf der fertigen Oberfläche bleiben würden. Es fährt auf einem Halbkreis mit dem angegebenen Radius ein, der in Bewegungsrichtung des Durchgangs in diesen übergeht, und fährt auf dem gespiegelten Halbkreis aus. Der Kreis liegt in der Ebene, die der Durchgang und die radiale Linie von der Achse aus bilden, sodass er sich wie das Eintauchen vom Bauteil abhebt, und das Werkzeug behält dabei seine Ausrichtung: Der Drehtisch dreht sich während eines Anfahrwegs nicht. Ein Anfahrweg wird überall verwendet, wo das Werkzeug abhebt: zum ersten Durchgang, zwischen den Durchgängen, außerdem an jeder Stelle, an der eine Luftlücke einen Durchgang teilt, und vom letzten Durchgang weg. Jeder Anfahrweg wird geprüft, bevor er geschrieben wird: Er muss unter dem Rückzugsradius (oder dem Radius der Sicherheitshöhe) bleiben, und kein Teil des Werkzeugs - die Kugel, die Spannut, der Schaft und der Werkzeughalter, jeweils mit eigenem Durchmesser und eigenem flachem Ende, allseitig um ein etwaiges Aufmaß vergrößert (auch am flachen Ende) - darf das Bauteil an irgendeiner Stelle entlang des Eintauchens oder Abhebens, des Halbkreises oder der Drehung eines geneigten Werkzeugs in der Luft berühren. Die Anfahrwege werden gegen das Modell geprüft, nicht gegen das Rohteil: Ein Anfahrweg in eine Lücke, in der noch Rohteil steht, fährt im Vorschub hindurch, so wie es das Eintauchen täte. Ein Anfahrweg, der die Prüfung nicht besteht, wird weggelassen: Der betreffende Durchgang behält sein Eintauchen oder Abheben, und die Hinweise nennen den Durchgang und den Grund. Der letzte Hinweis zählt die geschriebenen Anfahrwege. Ein Radius, der nicht über 0 liegt, wird abgelehnt und dabei beim Namen genannt.

<a id="stepdown-on-rotary-guided"></a>

### Schnitttiefe bei Rotary Guided

**Stepdown (radial)** auf der Registerkarte Passes (mm, standardmäßig leer) führt das Schruppen des Bauteils in Ebenen aus, mit denselben geführten Durchgängen, die auch das Schlichten übernehmen. Die Ebenen folgen der Gesetzmäßigkeit von [Schnitttiefe bei Rotary Flow](#stepdown-on-rotary-flow):

- Die erste Ebene hält die Durchgänge außerhalb eines Zylinders, der eine Schnitttiefe innerhalb des Außenradius des Rohteils der Aufspannung liegt; jede folgende Ebene hält sie außerhalb eines Zylinders, der eine weitere Schnitttiefe weiter innen liegt. Die letzte Ebene ist der Durchgang zum Schlichten selbst, mit dem **Stock to leave** des Arbeitsgangs (oder auf dem Bauteil, wenn dieses 0 ist). Somit reicht der Schnitt keiner Ebene um mehr als eine Schnitttiefe unter die Ebene darüber, radial gemessen.
- **Leerschnitte werden übersprungen.** Ein Stück eines Durchgangs, das außerhalb des Rohteils liegt oder das die Ebene darüber bereits geschnitten hat, wird nicht mit Vorschub gefahren. Jeder Durchgang wird in den Abschnitten ausgeführt, in denen ein Schnitt im Rohteil entsteht. Zwischen zwei Abschnitten erfolgt der Rückzug des Werkzeugs entlang der Radialen bis zum Leerwegzylinder, dann folgen das Teilen und das Eintauchen entlang der nächsten Radialen, wie zwischen zwei Durchgängen. Eine Ebene, die nichts schneidet, entfällt, und die Hinweise geben dies an. Diese Version betrachtet als Rohteil den Zylinder um das Rohteil der Aufspannung, nicht das Rohteil, das frühere Arbeitsgänge abgetragen haben.
- Jede Ebene wird gegen das um das Aufmaß vergrößerte Bauteil geprüft, und das gesamte Programm noch einmal mit der tatsächlichen Kugel gegen das Bauteil. Die Simulation (Verify) trägt das Rohteil Bewegung für Bewegung ab, sodass Schaft und Werkzeughalter jeder Ebene gegen das Rohteil geprüft werden, das die vorhergehenden Ebenen übrig gelassen haben.
- **Do not touch** wirkt auf jeder Ebene so wie beim Durchgang zum Schlichten: Jede Ebene hält kurz vor einem geschützten Element an und setzt sich dahinter fort, und jeder Leerweg und jede Verbindung zwischen Ebenen wird gegen die Elemente geprüft. Eine Ebene, bei der die geschützten Elemente nichts zum Schneiden übrig lassen, so dass kein Schnitt bleibt, entfällt, und die Hinweise geben dies an.
- Die Leerweg- und Sicherheitsabstandszylinder werden bei Bedarf angehoben, damit die Kugel das Rohteil nicht berührt. Die Notes geben an, wann dies der Fall ist.
- **Max passes** begrenzt die Anzahl der Stufen. Ein Rohteil, das mehr Stufen benötigt, wird abgelehnt und nie in weniger Stufen geschnitten. Der Wert kann nur zusammen mit einer Schnitttiefe gesetzt werden: Wird die Schnitttiefe wieder auf einen Durchgang zurückgestellt, wird er gelöscht.
- Die Notes nennen die Schnitttiefe, die Ebenen und ihre Zylinder sowie jede entfallene Ebene.
- Ein leeres Feld ergibt dasselbe Programm wie zuvor, und die Projektdatei schreibt die Schlüssel nicht. Über MCP setzen Sie `stepdown` und `max_passes` in den `params` von `add_operation` oder `edit_operation`.
- Eine Schnitttiefe erfordert das Rohteil der Aufspannung und eine über die Mitte schneidende Kugel: In jeden Abschnitt wird durch Eintauchen entlang des Radius eingefahren, in das Rohteil, das die Ebene darüber übrig gelassen hat. Ein **Lateral shift** funktioniert mit einer Schnitttiefe; Voreilwinkel und seitliches Schwenken werden bei dieser Art weiterhin abgelehnt, mit oder ohne Schnitttiefe.
- Eine Schnitttiefe mit eingeschaltetem **Tangential lead** wird abgelehnt, und die Meldung nennt dies ausdrücklich. Ein Anfahrweg wird gegen das Bauteil geprüft, nicht gegen das Rohteil, das die Ebenen darüber übrig gelassen haben, und sein Bogen verläuft über den Anfang des Abschnitts hinaus: Jenseits des Bauteilendes ist das Rohteil, in dem noch keine Ebene einen Schnitt ausgeführt hat. Schalten Sie den Anfahrweg für die Ebenen zum Schruppen aus; der Durchgang zum Schlichten ohne Schnitttiefe kann ihn behalten. Eine Schnitttiefe, die nicht über 0 liegt, ein Max passes unter 1 oder ein Max passes ohne Schnitttiefe wird abgelehnt, wenn Sie den Wert übernehmen oder die Datei öffnen.

**Häufige Ablehnungen:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (Rotary Guided bearbeitet gewählte Kantenketten – im Abschnitt Geometry wählen); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (ein Kugelkopffräser, ein flacher Schaftfräser oder ein Torusfräser ist als Werkzeug erforderlich); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (bei diesem Torusfräser ist die Span-Nutlänge kürzer als der Eckenradius; verwenden Sie einen Torusfräser, dessen Nut den ganzen Eckenradius erreicht); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (ein Aufmaß ist für einen flachen Fräser oder Torusfräser noch nicht nachgewiesen); "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (die Führungskette kehrt entlang der Achse um, ein Durchgang kann ihr nicht von Ende zu Ende folgen; eine Kante wählen, die in Durchgangsrichtung am Bauteil entlang läuft, keine Endschleife und keinen Rand); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (die Führungskette erstreckt sich axial über weniger als einen Kugeldurchmesser; eine längere Führung wählen); "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (die Führungsketten widersprechen sich an einer axialen Position; Führungen wählen, die einer Nut folgen, oder Führungen an verschiedenen Positionen); "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (die Kugel würde die Drehachse kreuzen; eine kleinere Kugel verwenden); "Rotary Guided: a lateral shift needs a stated rotation axis ..." (ein seitlicher Versatz erfordert eine angegebene Drehachse); "Rotary Guided: a stepdown needs the setup's stock ..." (eine Schnitttiefe erfordert das Rohteil der Aufspannung); "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (in jeden Abschnitt wird durch Eintauchen entlang des Radius eingefahren; diese Kugel schneidet nicht über die Mitte); "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (jede Ebene wird nur entlang der Radialen des Eintauchens gegen das Rohteil nachgewiesen, das die Ebenen darüber stehen gelassen haben; den tangentialen An- und Abfahrweg ausschalten oder die Schnitttiefe leer lassen); "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (es werden mehr Ebenen benötigt, als die maximale Anzahl der Durchgänge erlaubt; diese oder die Schnitttiefe erhöhen); "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (max_passes begrenzt die Ebenen der Schnitttiefe; Schnitttiefe setzen oder max_passes leeren). Auf einer Maschine mit begrenztem Verfahrweg des Rundtischs wird ein Durchgang, der über den Verfahrweg hinaus dreht, abgelehnt, und der Postprozessor wird gesperrt, wobei die Meldung dies ausdrücklich nennt.

## Mehrachsiges Schruppen

<!-- catalog:examples:start -->
**Beispielfälle**

Noch kein Katalogfall.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Ansicht von Ebenen beim Schruppen mit Werkzeugachsen, die sich nahe an Wänden neigen.](../../../operation-paths.svg#MultiAxisRough)

**Für:** das ebenenweise Schruppen der 3D-Tasche, Bewegung für Bewegung, wobei die Arbeitsspindel dort angestellt wird, wo eine Wand oder Ecke es erfordert, und senkrecht bleibt, wo eine Bodenfläche dies nicht verlangt. Wählen Sie diesen Arbeitsgang statt 3D-Tasche, wenn der Schaft oder der Werkzeughalter bei senkrechter Stellung an eine tiefe Wand reichen würde.

**Auswahl:** keine; das Schruppen erfolgt um das gesamte Modell. Wie eine [3D-Tasche](@/guide/operations/operations-3d.md#3d-pocket) über das ganze Modell räumt der Arbeitsgang bis zum Umriss des Rohteils aus, einschließlich Rohteilmaterial weit von der Silhouette entfernt, und setzt sich über offene Kerbenmündungen hinweg fort, ohne einen Steg in Breite des Werkzeugradius stehen zu lassen. Andere Bauteile bleiben durch dieselben Prüfungen geschützt.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Stepdown (Schnitttiefe) | 5 |
| Durchgänge | Stepover / Stock to leave (Seitliche Zustellung / Aufmaß) | 3 / 0 |
| Durchgänge | Strategy (Strategie) | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Durchgänge | Lead (Voreilung) / Side tilt (seitliches Schwenken) / Max tilt (maximales Schwenken) | 0 / 0 / 90 |
| Durchgänge | Avoid shank collisions (Kollisionen des Schafts vermeiden) | aus |
| Durchgänge | Tolerance (Toleranz) | 0.05 (das Budget der Prüfung) |
| Anfahrweg / Abfahrweg | Entry (Eintauchen) | Plunge (Eintauchen) |

Die Ablehnungen sind die der 3D-Tasche, zuzüglich der oben genannten Prüfungen der Werkzeugstellung.

<a id="multi-axis-deburr"></a>

## Mehrachsiges Entgraten

<!-- catalog:examples:start -->
**Beispielfälle**

Noch kein Katalogfall.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Schnitt eines Werkzeugs zum Anfasen, das auf eine Kantenbrechung geschwenkt ist, mit einer Flanke auf der Fasenebene.](../../../operation-paths.svg#MultiAxisDeburr)

**Für:** die Kantenbrechung durch [Entgraten](@/guide/operations/operations-3d.md#deburr), wobei die Werkzeugachse auf jede Brechung geschwenkt wird. Eine Flanke des Kegels liegt auf der Fasenebene, sodass Kanten, die ein senkrechter Kegel nicht erreicht, dieselbe Brechung erhalten.

**Auswahl:** keine; wie beim Entgraten werden die freiliegenden Kanten des Modells gefunden, mit denselben Kantenfiltern und derselben Brechungsgröße. Das Rohteil muss das Quellmodell selbst sein. Die Aufspannung kann weitere Bauteile enthalten. Jede Bewegung wird bei ihrem eigenen Schwenken gegen diese geprüft, und auch während sich das Schwenken ändert. Das Werkzeug weicht einem anderen Bauteil nicht aus: Eine Werkzeugbahn, die in ein solches eindringt, wird trotzdem erzeugt, aber die Simulation markiert sie, und der Postprozessor lehnt sie ab. Dieselbe Prüfung läuft beim Postprozessor erneut, sodass auch ein Bauteil gefunden wird, das Sie später hinzufügen oder verschieben.

Eine geschlossene Kantenschleife, die sich zum Werkzeug hin wendet, etwa die Öffnung eines Fensters oder der Rand einer Tasche, erhält ringsum in einem Stück ihren Schnitt. An jeder Ecke dreht das Werkzeug dort, wo sich die Spitzenlinien der beiden Kanten treffen (die Gehrung), nicht am Eckpunkt, sodass die Ecke und beide Enden jeder geraden Kante die Brechung erhalten.

**Werkzeug:** ein Fasenfräser. Eine andere Werkzeugart wird abgelehnt ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ..." (Mehrachsiges Entgraten legt eine Flanke des Kegels auf die Brechung und benötigt einen Fasenfräser)).

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Geometrie | Break width (Brechungsbreite) | 0.5 |
| Geometrie | Minimum edge angle (minimaler Kantenwinkel) | 40 |
| Geometrie | Unreachable edges (Unerreichbare Kanten) | Skip with note (mit Hinweis überspringen) oder Refuse (ablehnen) |
| Durchgänge | Axis mode (Achsmodus) | 5-axis tilt (Schwenken) oder 4-axis rotary, A about X (Drehtisch, A um X) |
| Durchgänge | Lead / lag / max tilt (Voreilung / Nacheilung / max. Schwenken) | 0 / 0 / 30 |
| Durchgänge | Shank and holder guard (Schutz für Schaft und Werkzeughalter) | Immer aktiv |

Die Obergrenze für das Schwenken, die Voreilung und die Nacheilung sind jeweils auf 0 bis 85 Grad begrenzt, und 0 ist zulässig. Ein Wert außerhalb des Bereichs wird mit Angabe von Feldname, Bereich und Wert abgelehnt, zum Beispiel "max_tilt_deg must be from 0 to 85 degrees (got 86)". Eine Schräglage, also die Differenz zwischen Voreilung und Nacheilung, die über der Obergrenze für das Schwenken liegt, wird mit Angabe der drei Werte abgelehnt. MCP `list_operation_types` nennt den Bereich der drei Felder.

**Erreichbarkeit.** Hier wird das maximale Schwenken von der natürlichen Stellung der Kante aus gemessen, und Voreilung minus Nacheilung muss innerhalb davon bleiben. Eine Kante ohne freie Stellung innerhalb des maximalen Schwenkens ist nicht erreichbar: **Skip with note** lässt sie aus und bricht die anderen, **Refuse** stoppt den Arbeitsgang. Kegel, Schaft und Werkzeughalter werden bei jeder Stellung gegen das Bauteil geprüft. Wenn Kanten freiliegen, aber keine Stellung eine davon erreicht, wird der Arbeitsgang mit der Meldung "no pose reaches the picked edges" abgelehnt (keine Stellung erreicht die gewählten Kanten; statt der gewählten Kanten kann die Meldung auch die freiliegenden Kanten innerhalb des programmierten Fensters nennen). Die Meldung nennt das maximale Schwenken, die Anzahl der Segmente außerhalb davon und die Anzahl der durch Schaft, Werkzeughalter oder Kegel blockierten Segmente, jeweils mit der ersten Stelle. Erhöhen Sie **Max tilt**, verwenden Sie Axis5, verwenden Sie ein Werkzeug, das weiter aus seinem Werkzeughalter herausragt, oder brechen Sie diese Kanten in einer anderen Aufspannung.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
