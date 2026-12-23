+++
title = "Ein Programm einfahren"
description = "Simulation, Verify und die Bedeutung seiner Ablehnungen, Trockenlauf, Einzelsatz und die Erstteilprüfung."
weight = 7
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

## Die Grundlagen

Ein Programm ist die Behauptung, dass eine Werkzeugbahn sicher ist und das richtige Material abträgt. Weisen Sie das in Stufen nach, von denen jede billiger ist als ein Crash:

1. Mit **Simulate** den Schnitt am Rohteil simulieren und das Ergebnis mit dem Modell vergleichen.
2. **Trockenlauf** an der Maschine mit ausgeschalteter Hauptspindel und dem Werkzeug deutlich über dem Bauteil (zum Beispiel mit angehobener Nullpunktverschiebung in Z), wobei Sie die gesamte Werkzeugbahn auf Unerwartetes beobachten.
3. **Einzelsatz** für die ersten Schnitte: Zeile für Zeile, mit heruntergeregelten Overrides für Vorschub und Eilgang, eine Hand am Stopp und den Restweg im Blick.
4. **Erstteil.** Fertigen Sie ein Teil, messen Sie es und fahren Sie erst dann die Serie.

Die Software prüft die Fakten zu Modell, Rohteil, Werkzeug und Maschine, die ihr vorgegeben wurden. Sie kann weder eine Spannpratze sehen, deren Eingabe Sie vergessen haben, noch eine falsche Werkzeuglänge.

## Was CamCraft tut

- **Simulate** spielt das Programm gegen das Rohteil ab. **Deviate** färbt ein, wo Material stehen geblieben ist oder wo das Programm einen Schnitt in das Bauteil gemacht hat, und **Frame rest** und **Frame gouge** springen jeweils zur schlimmsten Stelle. **Paths** zeigt die zwischengespeicherten Werkzeugbahnen zusammen an.
- **Verify** läuft bei **Post**. Es schreibt das Programm nur, wenn jeder Arbeitsgang generiert und aktuell ist, keiner eine blockierende Warnung trägt und das gesamte Programm die Prüfung besteht: keine Konturverletzung am Bauteil, keine Bewegung trifft eine Spannvorrichtung, kein Eilgang führt durch das Rohteil und keine Bewegung überschreitet eine Grenze, die die eingebundene Maschine angibt. Siehe [NC-Ausgabe](@/guide/check-and-post/posting.md).
- **Was eine Ablehnung bedeutet.** Die Meldung nennt den Arbeitsgang und das Problem. Eine Ablehnung wegen Konturverletzung bedeutet, dass der simulierte Fräser Material des Modells abgetragen hat; eine Ablehnung wegen einer Warnung nennt die markierten Bewegungen, die im Ansichtsfenster gekennzeichnet sind. Die Tabelle der häufigen Meldungen steht unter [Eine Ablehnung lesen](@/guide/reference/refusals.md) und [Fehlerbehebung](@/guide/reference/troubleshooting.md).
- **Warum ablehnen statt warnen.** Eine Warnung in einem Dialog wird weggeklickt, und das Programm wird trotzdem vom Postprozessor ausgegeben. Wo die Ausgabe das Werkzeug in das Bauteil oder eine Spannvorrichtung fahren könnte, schreibt CamCraft nichts und lässt eine vorhandene Datei unverändert. Hinweise werden am Arbeitsgang angezeigt, ohne die Ausgabe durch den Postprozessor zu blockieren. Beispiele sind die Qualität der Rautiefe, der Suchweg des Messtasters, die Reichweite der Nuten, die Wahl des Eintauchens und der Eingriff. Lesen Sie diese Hinweise vor der Bearbeitung; ein Hinweis ersetzt nicht die Kollisionsprüfungen.
- **"Not judged" (nicht beurteilt) heißt nicht "in Ordnung".** Eine Suche nach verdecktem Material, die ihr Rechenbudget ausschöpft, wird als nicht beurteilt gemeldet und hält den Postprozessor-Lauf zurück. Sie zählt nie als Restmaterial von null. Wenn die Rohteilsimulation des Programms nicht abgeschlossen werden kann, meldet sie den Grund. Der Postprozessor-Lauf kann nur dann fortgesetzt werden, wenn aktuelle Prüfungen der Arbeitsgänge das Programm abdecken und die anderen erforderlichen Prüfungen bestanden sind; andernfalls wird er abgelehnt. Im Modus Envelope wird ein gerader, senkrecht stehender Schnitt mit einem Schaftfräser mit flacher Stirn oder einem Torusfräser gegen den Volumenkörper des Modells auf Konturverletzungen geprüft; jeder Bogen und jeder geneigte Schnitt mit diesen Werkzeugen wird vorsorglich als Konturverletzung abgelehnt. Bei einem 3D Finish Waterline mit diesen Fräsern misst Envelope anschließend das Restmaterial: Stufenspuren zwischen den Ebenen erscheinen als Hinweis zur Rautiefe, und Restmaterial in einer Ecke, die enger als der Fräser ist, wird benannt (MCP-Art `rest_unformed`) und hält den Postprozessor-Lauf zurück. Bei jedem anderen Schnitt mit flachem Schaftfräser oder Torusfräser misst Envelope das Restmaterial nicht. Nach Abschluss der Geometrieprüfung für den senkrechten Fall meldet es `flat or bull-nose rest unmeasured from move <n>` (MCP-Art `rest_unjudged`) und hält den Postprozessor-Lauf zurück, statt das Restmaterial als null zu behandeln. Ein Bogen oder geneigter Schnitt, der nicht beurteilt werden kann, meldet stattdessen eine Konturverletzung, ohne diese Warnung zum Restmaterial. (3D Finish akzeptiert einen flachen Schaftfräser oder Torusfräser nur im Muster Waterline; die anderen Envelope-Arbeitsgänge zum Fräsen erfordern weiterhin Kugelkopffräser.)
- **Rohteilmaterial, das eine Kugel nicht erreichen kann.** Bei einem senkrecht stehenden Durchgang mit Kugelkopffräser wird Rohteilmaterial, das unter dem eigenen Material des Bauteils verborgen ist – eine geschlossene Querbohrung, eine Hinterschneidung – und das keine Stellung der Kugel von oben berühren kann, ohne einen Schnitt in das darüberliegende Bauteil auszuführen, mit seiner Tiefe und Lage benannt (MCP-Art `beyond_reach`) und hält den Postprozessor-Lauf nicht zurück: Eine andere Aufspannung oder ein Hinterschneidungsfräser muss es zerspanen. Bei einem geneigten Durchgang bleibt dieses Material das Restmaterial des Durchgangs und hält den Postprozessor-Lauf zurück; bei einem Kugelfräser mit Hals endet die Reichweite am Hals, daher hält auch Rohteilmaterial unter einem Überhang, unter dem der Hals hindurchpassen könnte, den Postprozessor-Lauf zurück.
- **Setup sheets** (Aufspannpläne) führen für den Bediener die Werkzeuge jeder Aufspannung in der Reihenfolge der Werkzeugwechsel mit geschätzter Zeit auf.

Eine grün bestandene Prüfung ist keine Garantie. Führen Sie bei jedem neuen Programm die oben genannten Schritte Trockenlauf, Einzelsatz und Erstteilprüfung aus.

## Rohteilsimulation in CamCraft

Diese Punkte beschreiben, was die Rohteilsimulation in dieser Version tut:

- Wenn die Zeile Stock (Rohteil) der aktiven Aufspannung im Browser ausgeblendet ist, meldet die Zeile unter der Wiedergabesteuerung der Simulation: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Das Rohteil ist ausgeblendet, daher wird der Materialabtrag nicht angezeigt. Blenden Sie die Zeile Stock im Browser ein, um ihn zu sehen.)
- Wenn das Programm mehr als eine Aufspannung hat, zeigt die Simulation das unbearbeitete Rohteil. Dies dient nur der Anzeige. Die Wiedergabekarte meldet "Uncut stock shown (display only)" (Unbearbeitetes Rohteil angezeigt, nur zur Anzeige), und die Zeile über der Ansicht nennt das Rohteil, das die Arbeitsgänge verwenden, zum Beispiel "the operations of Setup2 use what Setup1 leaves behind" (die Arbeitsgänge der zweiten Aufspannung verwenden, was die erste übrig lässt). Die Einstellungsseite einer solchen Aufspannung sagt dies ebenfalls.
- Die Feld-Engine führt lange Durchgänge und tiefes Eintauchen eines breiten Werkzeugs in Teilstücken als Schnitt aus. Auch eine kurze Bewegung eines breiten Werkzeugs trägt Material ab. Zuvor lehnte die Feld-Engine Bewegungen ab, die die Spalten-Engine schnitt.
- Eine Rohteilseite, die wenige Gleitkommaschritte länger als eine ganze Anzahl von Zellen ist, erhält keine zusätzliche Spalte, Scheibe oder Bewertungszelle.
- Eine durch Schnitt erzeugte Bodenfläche, die auf dem Abtastgitter liegt, wird mittels Marching Tetrahedra zu einem gültigen geschlossenen Volumenkörper vernetzt (Netz), auch wenn ihre Abtastwerte winzige Werte mit beiden Vorzeichen liefern.
- Die Prüfung auf ein geschlossenes Netz lehnt eine Kante ab, die zu vier oder mehr Facetten gehört, nicht nur bei einer ungeraden Anzahl. Ein solches Netz fällt auf Marching Tetrahedra zurück.
- Der Rohteilexport schreibt das Netz eines bearbeiteten Rohteils als geschlossenen Volumenkörper, auch dort, wo seine Eckpunkte enger beieinander liegen als die Gleitkommagenauigkeit der STL-Datei. Vor dem Schreiben verschmilzt und prüft er die Eckpunkte, die in der Datei zusammenfallen.
- Ein senkrechter Eilgang beim Fräsen, der das fertige Teil kreuzt, wird blockiert. Ältere Caches vom Schlichten müssen neu erzeugt werden.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
