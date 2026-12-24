+++
title = "Reihenfolge der Arbeitsgänge"
description = "Wie Sie die Arbeitsgänge eines Auftrags anordnen und wie CamCraft Ihnen hilft, die Reihenfolge zu prüfen."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Die Reihenfolge eines Programms ist eine fertigungstechnische Entscheidung und gehört zu den wichtigsten Fähigkeiten in CAM. Dieselben Arbeitsgänge können in anderer Reihenfolge schneller zerspanen, das Werkstück besser halten, beim Schlichten eine schönere Oberfläche hinterlassen oder ein Werkzeug brechen. Der Postprozessor von CamCraft gibt die Arbeitsgänge in der Reihenfolge aus, in der der Browser sie anzeigt; die von Ihnen gewählte Reihenfolge ist also die, die die Maschine ausführt.

## Grundsätze und ihre Gründe

- **Zuerst planfräsen.** Das Planfräsen erzeugt eine ebene Bezugsfläche und einen bekannten Z-Wert. Jede folgende Tiefe wird von einer Oberfläche gemessen, die durch Ihren Schnitt entstanden ist, nicht von einem rauen Sägeschnitt.
- **Schruppen vor dem Schlichten.** Die Schruppbearbeitung entfernt den größten Teil des Werkstoffs und lässt ein gleichmäßiges Aufmaß stehen. Der Schlichtdurchgang führt dann einen Schnitt mit geringer, konstanter Last aus; das hält Abdrängung und Werkzeugverschleiß gleichmäßig und die Oberfläche einheitlich.
- **Schwere Schnitte, solange das Bauteil steif ist.** Entfernen Sie das Hauptvolumen, solange das Rohteil noch ein massiver Block ist. Dünne Wände, hohe Rippen und kleine Zapfen kommen zuletzt, denn sobald sie frei stehen, federn sie, rattern und können sich unter dem Schnitt bewegen.
- **Zuerst große Werkzeuge, dann kleine Werkzeuge für das, was diese stehen gelassen haben.** Ein großer Fräser räumt schnell aus, kommt aber nicht in enge Ecken. Ein kleinerer bearbeitet dann nur das, was übrig ist; er ist daher nur kurz im Eingriff und hat weniger Verschleiß.
- **Bohrungen in Stufen.** Zuerst anbohren oder zentrieren, damit der Bohrer genau an der richtigen Stelle ansetzt und nicht verläuft, dann bohren, dann reiben, aufbohren oder mit Gewindebohrer oder Gewindefräser das Gewinde herstellen. Ob Sie vor oder nach einer Tasche an derselben Stelle bohren, hängt von der Spanabfuhr und vom Durchbruch ab: Wird zuerst gebohrt, hat der Taschenfräser eine Startbohrung; wird danach gebohrt, trifft der Bohrer auf eine ebene Bodenfläche statt auf eine unterbrochene.
- **Fasen und Entgraten zuletzt.** Brechen Sie eine Kante erst, wenn die Flächen, die sie bilden, fertig bearbeitet sind, sonst hinterlässt der nächste Durchgang einen neuen Grat oder entfernt die Fase.
- **Werkzeugwechsel oder Gruppierung nach Features.** Alle Arbeitsgänge eines Werkzeugs zusammen auszuführen, spart Werkzeugwechsel. Alle Arbeitsgänge eines Features zusammen auszuführen, kann erneutes Positionieren sparen und hält das Schruppen und das Schlichten eines Features zeitlich nah beieinander. Keines von beiden ist immer im Vorteil: Bevorzugen Sie weniger Wechsel, es sei denn, das Bauteil bewegt sich oder kühlt ab zwischen den Durchgängen, die zueinander passen müssen.
- **Nach Aufspannung gruppieren.** Erledigen Sie in der ersten Aufspannung alles, was die zweite braucht, um das Bauteil zu halten und in seiner Lage zu bestimmen: eine saubere Bezugsfläche, eine rechtwinklige Kante, eine Bohrung zur Lagebestimmung. Siehe [Aufspannungen](@/guide/set-up/setups.md).
- **Drehen.** Stirnfläche plandrehen, außen schruppen, außen schlichten, Einstich drehen, Gewinde schneiden, dann das Bauteil abstechen. Führen Sie die Innenbearbeitung (Bohren und Ausdrehen) aus, bevor das Bauteil durch tiefe Einstiche oder eine große Auskraglänge geschwächt ist.
- **Mehrachsbearbeitung.** Gruppieren Sie die Durchgänge, die denselben Winkel beim Schwenken oder Teilen haben, und legen Sie die Reihenfolge der Teilstellungen so fest, dass die Rundachse einen möglichst kurzen Verfahrweg hat.

Dies sind Gewohnheiten, keine Gesetze. Ein dünnes, langes Bauteil wird vielleicht besser in der Mitte des Programms geschlichtet, damit es steif bleibt, und ein weicher Werkstoff braucht vielleicht gar kein separates Schlichten. Entscheiden Sie nach dem Bauteil, das Sie vor sich haben.

## Wie CamCraft die Reihenfolge unterstützt

### Reihenfolge ändern

Ziehen Sie einen Arbeitsgang im Browser, um ihn zu verschieben, oder rufen Sie das MCP-Werkzeug `reorder_operation` auf, um einen Arbeitsgang vor oder hinter einen anderen derselben Aufspannung zu verschieben. Beide Wege führen denselben widerrufbaren Befehl aus, sodass ein einziges Rückgängigmachen die Verschiebung zurücknimmt. Das Verschieben eines Arbeitsgangs in eine andere Aufspannung wird abgelehnt: Der Arbeitsgang gehört zu genau einer Aufspannung, erstellen Sie ihn daher stattdessen dort.

Die Reihenfolge wird mit dem Projekt gespeichert und ist die einzige Reihenfolge des Programms. Der Postprozessorlauf liest sie, ebenso die Simulation und das Restmaterial; was Sie im Browser sehen, ist also das, was ausgegeben und simuliert wird. Siehe [Postprozessorlauf](@/guide/check-and-post/posting.md).

### Spätere Arbeitsgänge sehen die früheren

Zu den Arten von Arbeitsgängen selbst siehe [Arbeitsgänge](@/guide/operations/_index.md).

CamCraft führt die Schnitte am Rohteil fortlaufend in der Reihenfolge des Programms aus, sodass ein Arbeitsgang das Material sieht, das die früheren übrig gelassen haben:

- **3D Pocket** hat eine Option **Rest roughing**: eine abschließende Stufenfolge, die mit halbem Stufenabstand im Schnitt abträgt, was die Ebenendurchgänge stehen gelassen haben.
- Die Prüfungen von **Drill** auf Reichweite und Werkzeugaufnahme lesen die Oberfläche, die die früheren Arbeitsgänge der Aufspannung hinterlassen. Bohren nach einer Tasche wird gegen die Bodenfläche der Tasche geprüft, nicht gegen die ursprüngliche Oberseite des Rohteils.
- Eine neue Aufspannung kann ihr Rohteil aus dem übernehmen, was die Aufspannung davor zurücklässt, sodass die Verifikation, die Restmaterialbearbeitung und die Prüfungen der Spannvorrichtung dieser Aufspannung das bearbeitete Bauteil sehen. Siehe [Rohteil in die nächste Aufspannung übernehmen](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Deshalb kann das Verschieben eines Arbeitsgangs ändern, was ein anderer tut. Generieren Sie nach einer Änderung der Reihenfolge die darauf folgenden Arbeitsgänge neu und prüfen Sie das Ergebnis.

### Ablehnungen, die von der Reihenfolge abhängen

CamCraft lehnt lieber ab, als mit einem fehlerhaften Programm einen Schnitt auszuführen (siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md)). Manche Ablehnungen ergeben sich aus der Reihenfolge, weil sie das Werkzeug gegen das Material prüfen, das an dieser Stelle steht:

- Ein Bohrer, dessen Spannut den Bohrungsgrund nicht erreicht, wird mit einer Meldung wie "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (Werkzeug ..., die Spannut reicht ... mm; dahinter fährt der Schaft mit Vorschub in nicht zerspantes Material, eine Kollision) abgelehnt. Da die Prüfung das Rohteil der früheren Arbeitsgänge liest, kann das Verschieben des Bohrers hinter eine Tasche, die die Oberfläche abgesenkt hat, die Ablehnung aufheben, und das Verschieben vor die Tasche kann sie wieder hervorrufen.
- Ein Schaft oder eine Werkzeugaufnahme, die im Freien steht, weil ein früherer Arbeitsgang der Aufspannung das Material dort abgeräumt hat, wird nicht beanstandet. CamCraft prüft jede Beanstandung eines Schafts oder einer Werkzeugaufnahme erneut gegen das, was die früheren Arbeitsgänge stehen gelassen haben, wie auch bei Eilgangbewegungen und beim Eintauchen. Eine Beanstandung bleibt bestehen bei einem Eilgang, einer geneigten Bewegung und der ersten Bewegung eines Bearbeitungszyklus sowie überall dort, wo das frühere Material nicht gelesen werden kann. Eine Werkzeugaufnahme über noch stehendem Material wird weiterhin abgelehnt.
- Ein Gewindebohrer wird an seinem Gewindekern geprüft. Ein Gewindebohrer, dessen Gewindesteigung zu grob ist, um einen Kern übrig zu lassen, wird mit einer Meldung abgelehnt, die ihn nennt ("tap leaves no thread core").

Auch die Reihenfolge wird geprüft. Ein Gewindebohrer oder ein Gewindefräser wird gegen das Rohteil geprüft, das das vorausgehende Programm hinterlässt: Eine Bohrung, die kein früherer Arbeitsgang der Aufspannung tief genug geöffnet hat, wird mit einer Meldung abgelehnt, die sie nennt ("the hole at (x, y) is not drilled yet"). Halten Sie diese Reihenfolge ein: anbohren, mit dem Bohrer bohren, dann Gewinde fräsen oder mit dem Gewindebohrer schneiden, und bestätigen Sie dies mit der Simulation.

Eine Durchgangsbohrung kann unter dem Bauteil ins Freie auslaufen. Wenn der Bohrer durch eine Lasche in einen Zwischenraum gedrungen ist, etwa in den Spalt zwischen den beiden Laschen eines Gabelkopfs oder in den freien Raum unter einem Überhang, darf der Gewindebohrer oder Gewindefräser in diesen Zwischenraum hinunterfahren. Die Prüfung liest das Material, das die früheren Arbeitsgänge tatsächlich über der Bohrung stehen gelassen haben, nicht nur die obere Oberfläche. Rohteil, das kein Bohrer geöffnet hat, wird weiterhin abgelehnt.

### Die Simulation als Prüfung

Gehen Sie vor dem Postprozessorlauf **Simulate** schrittweise in der Reihenfolge des Programms durch und verwenden Sie **Deviate**, um zu sehen, wo Material stehen bleibt oder wo das Programm einen Schnitt in das Bauteil gemacht hat. Eine falsche Reihenfolge zeigt sich oft zuerst dort: ein Werkzeug im Leerschnitt, ein Schlichtdurchgang, der auf eine dicke Schulter trifft, ein Bohrer, der in nicht zerspantes Material eindringt.

## Ein durchgerechnetes Beispiel

Eine kleine Platte, 80 x 50 x 20 mm, mit einer Tasche, vier Durchgangsbohrungen und einer angefasten Außenkante. Ein erster Entwurf, in der Reihenfolge, in der die Arbeitsgänge erstellt wurden:

| # | Arbeitsgang | Tool |
|---|---|---|
| 1 | Außenkante anfasen | Fasenfräser 90 Grad |
| 2 | Tasche (Schlichten, volle Tiefe) | Schaftfräser 6 mm |
| 3 | Vier Löcher bohren | Bohrer 8 mm |
| 4 | Oberseite planfräsen | Planfräser 50 mm |
| 5 | Tasche (Schruppen) | 12 mm Schaftfräser |

Nach dem Umsortieren mit dem Browser (oder mit `reorder_operation`):

| # | Arbeitsgang | Tool |
|---|---|---|
| 1 | Oberseite planfräsen | Planfräser 50 mm |
| 2 | Tasche (Schruppen) | 12 mm Schaftfräser |
| 3 | Tasche (Schlichten) | Schaftfräser 6 mm |
| 4 | Vier Löcher bohren | Bohrer 8 mm |
| 5 | Außenkante anfasen | Fasenfräser 90 Grad |

Warum die zweite Reihenfolge besser ist:

- Das Planfräsen rückt an den Anfang, sodass jede spätere Tiefe von der geschnittenen Oberseite aus gemessen wird.
- Die Tasche wird in erst Schruppen und dann Schlichten geteilt. Der große Fräser übernimmt die Hauptzerspanung, und der kleine räumt nur nach und schlichtet, anstatt dass der kleine Fräser alles erledigt.
- Die Bohrungen folgen auf die Tasche, sodass der Bohrer nicht durch eine vom Schruppen raue Taschenwand unterbrochen wird und seine Reichweite gegen die Oberfläche geprüft wird, die nun tatsächlich steht.
- Die Fase kommt zuletzt, nachdem die obere Fläche und die Taschenkanten, die sie bricht, fertig bearbeitet sind, sodass kein späterer Durchgang einen Grat daran hinterlässt.
- Die großen Werkzeuge laufen zuerst, und die empfindliche Schlichtbearbeitung läuft zuletzt.

Um von der ersten Liste zur zweiten zu gelangen, verschieben Sie "Face top" (Oberseite planfräsen) und die Tasche zum Schruppen an den Anfang, dann die Tasche zum Schlichten und den Bohrer, und "Chamfer outer edge" (Außenkante anfasen) ans Ende. Simulieren Sie dann und prüfen Sie das Ergebnis vor der NC-Ausgabe.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
