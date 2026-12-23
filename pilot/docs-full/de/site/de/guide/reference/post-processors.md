+++
title = "Postprozessor-API"
description = "Das .cps-Manifest, Hooks, Datensätze, Hilfsfunktionen und der Ablauf beim Debuggen."
weight = 8
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Ein CamCraft-Postprozessor ist eine einfache JavaScript-Datei mit der Endung `.cps`. Die Engine wertet sie einmal aus und ruft dann für jeden Eingabedatensatz ihre Hooks auf. Es gibt keine Importe, keine Dateisystemaufrufe und keine Verbindungen zur Steuerung. Verwenden Sie diese Referenz, um einen Postprozessor zu untersuchen, der über **Load post (.cps)** geladen wurde.

Diese Seite beschreibt das eigene Format von CamCraft. Ihre Quellen sind `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` und `crates/post/src/post/`. Der Code legt das aktuelle Verhalten fest.

## Manifest

Legen Sie die Manifestwerte auf oberster Ebene vor den Hooks fest. Boolesche Fähigkeits-Flags müssen `true` sein. Setzen Sie ein Flag erst, nachdem der Postprozessor dieses Verhalten implementiert und getestet hat. Eine Deklaration implementiert keine Unterstützung durch die Steuerung.

| Eigenschaft | Wert und Zweck |
|---|---|
| `description` | Für Menschen lesbarer Name des Postprozessors, auch in Ablehnungen verwendet. |
| `vendor` | Text zum Autor oder Lieferanten. Neue Postprozessoren des Projekts verwenden `"Camcraft"`. |
| `legal` | Rechtlicher Text oder Herkunftsangabe. |
| `certificationLevel` | Beschreibende Metadaten zur Kompatibilität; sie bescheinigen keine Maschinensicherheit. |
| `minimumRevision` | Beschreibende Metadaten zur Revision; sie wählen keine Engine-Semantik aus. |
| `extension` | Ausgabeendung, etwa `"nc"`, für von der App erzeugte Dateinamen. Das eigenständige CLI verwendet den ausdrücklich angegebenen Ausgabepfad. |
| `setCodePage` | Zuweisung von Kompatibilitätsmetadaten, die vorhandene Postprozessoren verwenden; sie konfiguriert keinen Ausgabe-Encoder. |
| `capabilities` | Numerische Maske: 1 für Fräsen, 2 für Drehen. Die App beurteilt damit, welche Arbeitsspindel der Postprozessor antreibt. |
| `serves` | Zeichenkette oder Array der Maschinenart: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Integrierte Postprozessoren haben zusätzlich eine Identität in der Registry. |
| `programUnits` | Unterstützte Programmeinheiten, normalerweise `"mm inch"` oder `"mm"`. Eine Anforderung in Zoll setzt `inch` voraus. |
| `endUnits` | Einheitenwörter, etwa `"G20 G21"` oder `"G700 G710"`; `"note"` unterstützt stattdessen einen Hinweis. Für die Option EndUnits erforderlich. |
| `coolantModes` | Liest `Coolant` und schreibt den ausgewählten Kühlschmierstoff-Code der Maschine. Ohne diese Angabe werden Anforderungen außer Flood abgelehnt. |
| `afterModes` | Implementiert `AfterOperation`, einschließlich angeforderter Halte oder Fahrten zum Referenzpunkt und Halte beim Wechsel der Aufspannung. |
| `liveTooling` | Implementiert radiale Bearbeitung mit angetriebenen Werkzeugen bei C-Winkeln der Arbeitsspindel. |
| `partInSpindle` | Schreibt auf einer Fräsmaschine einen Abschnitt für ein Teil in der Spindel: `G43 H` des Rohteils, den Werkstücknullpunkt der Station auf dem Maschinentisch und `M3` oder `M4`, keinen Werkzeugwechsel und X als Radius. |
| `axisInversion` | Implementiert den gespiegelten X/Y-Datenstrom der Engine, einschließlich der Änderungen an Kreisbögen und an der Korrektur. Auch für gespiegelte Werkstückkoordinatensysteme erforderlich. |
| `probeAxisInversion` | Implementiert verifiziertes Antasten auf gespiegelten Maschinenachsen. |
| `threadHands` | Liest `SpindleDirection` und schreibt die Drehrichtung der Arbeitsspindel, die für die Gewinderichtung nötig ist. |
| `workOffsetIndex` | Erhält `WorkOffset` als ab 1 gezählte Nummer. Ohne diese Angabe kommen die Nullpunktverschiebungen 1–6 als `G54`–`G59` an. |
| `workOffsetMax` | Höchste unterstützte Nummer einer Nullpunktverschiebung; Standard 6. Eine gültige Angabe ist eine ganze Zahl von 1 bis 1000. |
| `failOnWarning` | Bei `true` wird das gesamte Programm abgelehnt, wenn die Engine oder das Skript eine Warnung meldet. |
| `continuousThreading` | Implementiert die Spanbruch-Rückhübe als eine synchronisierte Kette. Das Handbuch der Steuerung muss die Synchronisation über aufeinanderfolgende NC-Sätze hinweg unterstützen. |
| `taperThreading` | Liest `TaperThread` und `Taper` des Gewindes (Durchmesseränderung je Länge entlang des Gewindes) und schreibt ein kegeliges Gewinde mit den Kegel-Wörtern der CNC-Steuerung (`G32 X Z F`-Durchgänge oder das Wort `R` von `G76` beim Fanuc-Postprozessor für Drehmaschinen). Ohne diese Angabe wird ein kegeliges Gewinde abgelehnt und niemals als gerades Gewinde ausgegeben. |
| `rotariesBeforeTraverse` | `true` besagt, dass das Skript die Rundtischachsen bei der sicheren Z-Höhe vor der ersten X/Y-Verfahrbewegung in die Stellung des jeweiligen Abschnitts dreht. Die Prüfung der ersten Verfahrbewegung liest das Werkstück dann in der Stellung des jeweiligen Arbeitsgangs. Ohne diese Angabe liest die Prüfung jede Stellung, die das vorherige Programm hinterlassen kann. Ein eigenes Skript des Benutzers, das diese Angabe macht, erhält einen Hinweis an der Werkzeugbahn. |
| `uprightReturn` | `true` besagt, dass das Skript am Anfang jedes Abschnitts, der auf einen geschwenkten Abschnitt folgt, vor dessen erster X/Y-Verfahrbewegung einen Rückzug auf eine sichere Höhe ausführt und die Rundtischachsen auf den Nullpunkt dreht. Ohne diese Angabe lehnt die Engine einen Abschnitt ab, der ohne angegebenen Winkel nach einem Abschnitt beginnt, der eine Rundtischachse abseits des Nullpunkts hinterlassen hat, und nennt diesen Abschnitt beim Namen. |
| `uprightReturnModel` | Der Name des Maschinenmodells, für das `uprightReturn` gilt, bei einem Skript, das eine Rundtischachse nur auf einem Maschinenmodell schreibt, zum Beispiel `"FluidNC 4-axis"`. Auf jeder anderen Maschine behandelt die Engine das Skript wie eines, das `uprightReturn` nicht deklariert. Ohne diese Angabe gilt die Deklaration auf jeder Maschine. |
| `traverseAtAxisTop` | `true` besagt, dass das Skript in jedem Abschnitt einen Rückzug der Werkzeugachse bis an das obere Ende ihres Verfahrwegs ausführt, anhält, damit der Bediener die Höhe der Werkzeugspitze und die X/Y-Werkzeugbahn prüft, die erste X/Y-Verfahrbewegung auf dieser oberen Höhe ausführt und dann in der Säule des Startpunkts zum programmierten Start abfährt. Beim Lauf des Postprozessors liest die Prüfung der ersten Verfahrbewegung dann die Höhe des Sicherheitsabstands nur gegen die Rohteiloberkante und gegen die Spannvorrichtungen in dieser Säule. Ohne diese Angabe liest die Prüfung die Höhe des Sicherheitsabstands gegen jede Spannvorrichtung der Aufspannung. Diese Deklaration wird nur bei einem mitgelieferten Postprozessor übernommen: Ein eigenes Skript des Benutzers wird ohne sie gelesen. Der Postprozessor Heidenhain Klartext setzt sie. |
| `manualToolChange` | Eine Liste der manuellen Werkzeugwechselarten, für die das Skript einen Halt schreibt, damit der Bediener jeden Werkzeugwechsel prüfen kann, zum Beispiel `["manual-retract-top"]`. Die Arten sind die aus `tooling.tool_change` der Maschine: `manual` und `manual-retract-top`. Wenn die Maschine eine manuelle Art angibt, die das Skript nicht auflistet, lehnt die Engine ab, bevor ein Hook läuft, und nennt dabei den Postprozessor und die Maschine beim Namen. Ein Skript, das eine Art auflistet, kann auch jede Maschine ablehnen, auf der seine Haltabfolge nicht geprüft wurde, weil der Rückzug und der Halt von Maschinenparametern abhängen. |
| `trunnionInverseKinematics` | `true` besagt, dass das Skript einen simultanen 5-Achs-Abschnitt auf einer AC-Tisch-Tisch-Maschine ohne RTCP (`controller.rtcp: false`) ausgibt. Die Engine rechnet jeden NC-Satz in Maschinenkoordinaten `X Y Z A C` um (B ist 0) und übergibt jedem Vorschubsatz seinen Vorschub als inverse Zeit als `InverseTimeFeed` (min^-1, für G93; null bei einem Eilgang und beim ersten Positioniersatz). `FeedRate` bleibt in mm/min. Die Engine lehnt Folgendes ab und nennt es beim Namen: einen Kreisbogen, einen festen Bearbeitungszyklus, eine Fräserradiuskorrektur, einen Datensatz für Antasten, Gewindeschneiden, Brenner oder Strahl, eine unvollständige Geometrie des Dreh-Schwenktischs und eine berechnete Stellung außerhalb des angegebenen linearen Verfahrwegs. Ohne diese Angabe erhält das Skript den Datenstrom unverändert. |
| `trunnionDatum` | `true` besagt, dass das Skript die Lage des Dreh-Schwenktischs der Aufspannung (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, jeweils `X Y Z` in mm) liest und jeden NC-Satz des Abschnitts bezogen auf diesen Werkstück-Bezugspunkt schreibt. Ein fehlender PARAM behält seinen Standardwert: `A.pivot` der Maschinendatei, einen Teileversatz von null, den Bezugspunkt in der Mitte des C-Planscheibentellers. Ohne diese Angabe lehnt die Engine einen Abschnitt ab, der einen der drei Werte angibt, und nennt ihn beim Namen. Die Ausnahme ist ein simultaner Abschnitt, den der Durchgang `trunnionInverseKinematics` ausgibt. |
| `lineEnding` | `"lf"` (Standard) oder `"crlf"`: das Ende jeder Programmzeile. Die Engine liest den Wert nach `onClose`, sodass `onOpen` ihn aus einer deklarierten Option setzen kann. Andere Werte werden abgelehnt, wobei die Meldung sie beim Namen nennt. |
| `linearizeArcs` | `true` schreibt jeden Kreisbogen-Datensatz über `onLinear` als gerade Sehnen, für eine CNC-Steuerung ohne G2/G3. Die Pfeilhöhe der Sehne ist `chordTolerance` (mm, 0.01, wenn nicht angegeben). Die Engine liest beide Werte nach `onOpen`; ein Wert für `chordTolerance`, der keine positive Zahl ist, wird abgelehnt, wobei die Meldung ihn beim Namen nennt. |
| `explains` | `"paren"` oder `"semi"`. Der Postprozessor muss `explain(...)` an seine NC-Sätze anhängen. |
| `commentMax` | Maximale Länge des Erläuterungskommentars, Begrenzungszeichen eingeschlossen; Standard 60. Der Wert muss eine ganze Zahl von 8 bis 255 sein, wenn Explain eingeschaltet ist. |
| `explainWords` | Optionale Bedeutungen des Dialekts: Text, `""`, um eine Bedeutung wegzulassen, oder `{said: "...", takes: "S"}`, um ein Wertwort einzubeziehen. |
| `explainTool` | `"station-offset"` für Werkzeugwörter an Drehmaschinen wie T0101; andernfalls verwenden Sie die gemeinsame Werkzeuginterpretation. |
| `declaredOptions` | Typisierte Optionen, die der Host anzeigt und die über CLI, MCP und Skripte angenommen werden. Siehe unten. |
| `wireEdm` | Implementiert Abschnitte für das Drahterodieren (Draht), einschließlich ihrer EDM-Bedingung. |
| `floatingTapping` | Implementiert ausdrücklich angefordertes Gewindebohren mit Ausgleichsfutter. Es macht aus starrem Gewindebohren kein Gewindebohren mit Ausgleichsfutter. |
| `tapChipBreak` | Schreibt die Tieflochschritte eines Gewindebohrers mit Spanbruch (ein Bearbeitungszyklus für den Gewindebohrer mit `Q` größer als null) in einem Zyklus, der die Arbeitsspindel und den Vorschub synchron hält, oder lehnt dies ab und nennt es beim Namen. Ohne diese Angabe wird ein Gewindebohrer mit Spanbruch abgelehnt. Nur der Fanuc-Postprozessor setzt sie: `Q` bei `G84` nach `M29 S`, wenn seine Option **Rigid tap M29 before G84** eingeschaltet ist. |
| `fineBoring` | Implementiert einen Bearbeitungszyklus zum Feinbohren mit seinem gemessenen seitlichen Versatz. |
| `millSpindleReverse` | Implementiert M04 für ein linksschneidendes Werkzeug zum Fräsen. |
| `leftHandTapping` | Liest `TapHand left` und schreibt einen Bearbeitungszyklus für Linksgewindebohren (G74 unter M04 beim Haas-Postprozessor). Ohne diese Angabe wird ein Linksgewindebohrer abgelehnt. |
| `wcsRotation` | Implementiert die Drehung des Werkstückkoordinatensystems auf Seite der CNC-Steuerung. Die Maschine muss außerdem die Unterstützung der Koordinatendrehung angeben. |
| `toolChangeMacros` | Optionale NC-Zeichenketten `{before: "...", after: "..."}` rund um den ersten Werkzeugwechsel und um jede andere Werkzeugnummer. Wiederholte Werkzeugnummern rufen den Hook trotzdem auf. |

Definieren Sie `workOffsetName(n)`, um in der UI den Namen anzuzeigen, den die Steuerung für die Nullpunktverschiebung mit dem Index `n` verwendet. Dies ist eine Hilfsfunktion für die Anzeige, kein Bewegungs-Hook. Eine Aufspannung mit dem Teil in der Spindel gibt jeden Abschnitt mit dem Werkstücknullpunkt der Maschinentisch-Station seines Werkzeugs aus, nicht mit dem Werkstücknullpunkt-Speicherplatz der Aufspannung. Die Ablehnung eines gedrehten Werkstücknullpunkts nennt dieses Stationswort. Die NC-Simulation macht dasselbe bei einer aktiven Aufspannung mit dem Teil in der Spindel: Ein Programm, das ein Stationswort angibt, wird abgelehnt, wobei die Meldung es beim Namen nennt (das Wort, das Werkzeug auf dem Maschinentisch und die Aufspannung; ein vom Aufrufer übergebener Nullpunkt hebt die Ablehnung nicht auf), und ein Wort, das von keiner verwendeten Station angegeben wird, wird als Abweichung abgelehnt, wobei die Meldung die Stationswörter nennt. Der Postprozessor legt einen solchen Abschnitt auf den XZ-Meridian und spiegelt eine `+X`-Station, was das Bezugssystem der Simulation nicht umkehren kann. Der ausgegebene G-Code ändert sich nicht. Ein gedrehter Werkstücknullpunkt bei einer Aufspannung mit dem Teil in der Spindel wird mit Angabe des Grundes abgelehnt: Der Abschnitt der Maschinentisch-Station ist die Lage des Teils, vom Werkzeug auf dem Maschinentisch aus gesehen, und er führt keine Drehung des Werkstückkoordinatensystems mit. Auch die NC-Simulation lehnt ein gedrehtes Werkstückkoordinatensystem ab, weil sie nur ein achsparallel ausgerichtetes Werkstückkoordinatensystem abbildet (einen Nullpunkt und ein Achsenvorzeichen, keine Drehung).

Ein nicht deklariertes `serves` lässt keine Plasma- oder EDM-Arbeiten zu. Bei anderen Maschinen prüft die App auch, ob der Postprozessor einen Dialekt für das Fräsen oder das Drehen verwendet.

Jeder Eintrag in `declaredOptions` hat ein `type` und ein dazu passendes `default`. Die Typen sind `boolean`, `integer`, `number`, `string` und `enum`. Optionale Felder sind `title`, `description`, `group`, `min` und `max`. Ein Enum benötigt nicht leere `choices`: Zeichenketten oder Objekte der Form `{id, title}`. Zum Beispiel: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Der Postprozessor liest den aufgelösten Wert als `postOptions.pauses`. Die Namen der Host-Optionen, darunter `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` und `BetweenSetups`, sind reserviert.

## Reihenfolge der Hooks und Argumente

Die Initialisierung lädt das Skript, validiert die Optionen und die unterstützten Koordinatentransformationen und veröffentlicht dann `machine`, `program`, `programTools` und `postOptions`. Sie ruft `onOpen()` einmal auf. Danach werden die Datensätze in der Reihenfolge des Datenstroms verarbeitet. Die Tabelle beschreibt Ereignisse und verlangt nicht, jede Zeile aufzurufen. `onClose()` läuft einmal nach dem letzten Datensatz.

| Ereignis | Hooks und Argumente |
|---|---|
| Programmstart | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Ein Parameter `SpindleSpeed` ruft anschließend `onSpindleSpeed()` ohne Argumente auf. |
| `TOOL` | `onToolChange(number, name)`, innerhalb etwaiger Werkzeugwechsel-Makros. |
| Abschnittsbegrenzungen | `onSection()` und `onSectionEnd()`. Die Bezeichnung ist kein Argument. |
| Bewegung | Zuerst `onCommand(name)`: `Rapid`, `Linear` oder `Circular`; dann `onRapid()`, `onLinear()` oder `onCircular()`. Ein Eintauchen verwendet `onPlunge()`, falls definiert, andernfalls `onLinear()`. |
| Bearbeitungszyklus | `onCommand("Drilling")`, dann `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` bei positiver Verweilzeit und `onCycleEnd()`. |
| Warnung | `onComment(text)`. Sie bleibt eine gezählte Warnung, auch wenn der Hook nichts ausgibt. |
| Korrektur | `onRadiusCompensation(side)`, wobei die Seite `left`, `right` oder `off` ist. |
| Begrenzungen des Gewinde-Bearbeitungszyklus | `onThreadCycle()` und `onThreadCycleEnd()`. Explizite Bewegungsdurchgänge folgen trotzdem; ein Postprozessor mit nativem Zyklus muss diese Durchgänge selbst herausfiltern. |
| Teilehandhabung | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Messanforderung | `onProbe()`. Dies ist getrennt von der Antastbewegung. |
| Antastbewegung und Ergebnis | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Plasma-Kopfdaten und Brenner | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Markierung | `onMark()`: eine Markierung an dem Punkt, an dem der letzte Bewegungsdatensatz endete, unter einem `PLASMA`-Header, der `MARK<ms>` angibt. `properties.MarkDwell` ist die Zeit in Sekunden. `properties.MarkHead` ist `torch` oder `marker`; bei `marker` liefert `machine.markingHead` die Werte `dx`, `dy` (mm), `on` und `off` oder ist `null`, wenn die Maschinendatei keinen Markierkopf angibt. Die Engine lehnt ein `MARK` ab, wenn das Skript kein `onMark` hat, wenn kein Header die Verweilzeit angibt oder wenn der Brenner gezündet ist. |
| Plasma-THC-Sperre | `onThcOff()` startet die Sperre der Höhenregelung vor ihrer ersten Bewegung. `onThcOn()` beendet die Sperre nach ihrer letzten Bewegung. Beide Hooks erhalten keine Argumente. |
| Verweilzeit des Plasmabrenners | `onTorchDwell(seconds)`: Der gezündete Brenner steht für `seconds` (0.001 bis 60) an dem Punkt still, an dem der letzte Bewegungsdatensatz endete – die Verweilzeit der Eckenregel an einer scharfen Ecke. Die Engine lehnt ein `DWELL` ab, wenn das Skript kein `onTorchDwell` hat oder wenn kein Brenner gezündet ist. |
| Benanntes Plasmasignal | `onSignalOn()` startet das Signal vor seiner ersten Bewegung. `onSignalOff()` beendet es nach seiner letzten Bewegung. Beide Hooks erhalten keine Argumente; der Name steht in `properties.Signal`. |
| Wasserstrahl | `onJetOn()` und `onJetOff()`: Der Strahl öffnet vor dem nächsten Bewegungsdatensatz und schließt nach dem vorherigen, unter dem `WATERJET`-Header des Abschnitts. |
| Programmende | `onClose()` |

Nur das Literal `false` von `onCommand` filtert diese Bewegung oder diesen Bearbeitungszyklus heraus. Die Engine zählt herausgefilterte Datensätze und zeigt sie im Trace an. Eine herausgefilterte Bewegung bewegt die Position der Engine nicht: Der nächste Datensatz beginnt am letzten Punkt, den das Programm geschrieben hat. Ein herausgefilterter Bearbeitungszyklus beginnt die nächste Kette trotzdem an der Bohrung (X, Y, R). Ein Programm mit einem herausgefilterten Datensatz ist unvollständig. Die App lehnt es ab und schreibt keine Datei; die Ablehnung nennt die Anzahl und jede Meldung `message()` des Postprozessors. Auch das Werkzeug `post` lehnt es ab, sofern Sie nicht `--allow-swallowed` angeben. Lebenszyklus-Hooks, einschließlich der Antast- und Brennerereignisse, umgehen `onCommand`. Die meisten Hooks können fehlen, aber die Engine lehnt fehlende Hooks für Korrektur, geschütztes Antasten oder Brennersteuerung ab, wenn solche Datensätze auftreten. THC-Sperren und benannte Signale erfordern beide Hooks ihres Paars und einen gezündeten Brenner. Anderes nicht unterstütztes Verhalten muss `message()` mit einer klaren Ursache aufrufen.

## Eingabedatensätze

Der `.cnc`-Datenstrom beginnt mit `; HSMW-CNC v1`. Ohne diesen Header akzeptiert der Parser das alte `.cl`-Format. Die Geometrie verwendet ganzzahlige Mikrometer; Vorschübe verwenden mm/min multipliziert mit 1000; Wörter für die Drehtischachsen verwenden Milligrad. Die Hooks erhalten Millimeter, mm/min, Grad und Sekunden. Der Parser bringt alte Markierungen für Bearbeitungszyklen in die Programm-Reihenfolge, bevor er die Datensatzindizes für den Trace vergibt.

| Datensatz | Inhalt |
|---|---|
| `PARAM name value` | Benannter Wert; Zeichenketten können Leerzeichen enthalten. Reelle Werte haben im Writer sechs Dezimalstellen. |
| `WARN text` | Warnung der Verifikation, wird gezählt und an `onComment` übergeben. |
| `TOOL number name` | 1-basierte Werkzeugnummer aus der Bibliothek und der Name des Werkzeugs. |
| `SECTION label` / `ENDSECTION` | Begrenzungen eines Arbeitsgangs. |
| `Rapid X i Y i Z i` | Endpunkt im Eilgang, im Absolutmaß. |
| `Feed X i Y i Z i F i` | Endpunkt der Vorschubbewegung im Absolutmaß und Vorschub. |
| `Plunge X i Y i Z i F i` | Endpunkt des Eintauchens im Absolutmaß und Vorschub. |
| `Arc CW` oder `Arc CCW`, gefolgt von XYZ/F und zwei Mittelpunktwörtern | `I J` wählt XY, `I K` wählt XZ, `J K` wählt YZ. Die Mittelpunkte sind im Absolutmaß angegeben, trotz des Eigenschaftsnamens `IJKIncrement`. |
| Bewegungssuffix `A i B i C i` | Vorgegebene Werkzeugwinkel. Sie legen die Lage der Spitze fest; sie bedeuten keine Drehpunktkorrektur. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Fester Bearbeitungszyklus. R ist die Rückzugshöhe, ENTRY die Höhe des Eintauchens, Q die Zustelltiefe beim Tieflochbohren, P die Verweilzeit in Millisekunden, AT der Ankerpunkt der Kette. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Die Korrektur bei der nächsten Bewegung einschalten oder aufheben. Ohne WEAR ist die folgende Werkzeugbahn die Kontur des Bauteils; mit WEAR (Verschleiß) ist sie die Bahn des Fräsermittelpunkts. |
| `THREAD …` / `THREAD END` | Beschreibung eines nativen Zyklus zum Gewindeschneiden um explizite Durchgänge. Die erforderlichen Wörter sind unten aufgeführt. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Teilehandhabung; die Übergabestationen sind 1-basiert. |
| `PROBE i` | Anforderung einer Messtoleranz. |
| `GUARD x y z F feed` | Geschützte Positionierung des Messtasters mit Stopp bei Kontakt. |
| `TOUCH x y z EXPECT x y z F feed M index` | Ziel des Messtasters, erwarteter Auslösepunkt, Vorschub und Messindex. Verwenden Sie `-`, wenn keine Messung erfolgt. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Inkrementelles Zurückfahren nach dem Auslösen des Messtasters, erwarteter Endpunkt und Vorschub. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Ergebnis des Messtasters: Nullpunktverschiebung n (0–5) setzen oder nur bestätigen. Wiederholen Sie die AXIS-Gruppen für die gemessenen Achsen. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Schnittfugenbreite, Höhen, Verzögerung, Korrektur und Vorschubmodus des Abschnitts. Nicht angegebene Höhen und Verzögerungen sind Sache der Automatik der Steuerung. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, optional `PARENTid SMALLfactor` | Eine Kontur beginnen; SMALL ist ein mit 1000 multiplizierter Vorschubfaktor. |
| `TORCH OFF Cid` | Dieselbe Kontur beenden. Bei gezündetem Brenner ist kein Eilgang erlaubt. |
| `MARK` | Eine Markierung (ein Körnerschlag) am Ende des vorherigen Bewegungsdatensatzes. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Höhensperre des Plasmabrenners und benannte Signale. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Der Header eines Wasserstrahlabschnitts, vor dessen `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Den Strahl für eine Kontur öffnen oder schließen. |
| `START X i Y i Z i` / `END` | Alte Positionsmarkierungen, die ohne Hook verarbeitet werden. |

Die Typen der Bearbeitungszyklen sind `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` und `FINEBORE`. Der Parser akzeptiert auch zusammengeschriebene oder getrennte Wörter mit Kennbuchstaben, wie `X1000`, `X 1000`, `X:1000` oder `X=1000`. Gewindedatensätze erfordern `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; optionale Flags sind `ALT 1`, `REP 1`, `DIP 1` und `AIR 1` (die Zustellung im Eilgang des Bearbeitungszyklus erfolgt im Leerschnitt). LEAD ist die Steigung als dezimaler Millimeterwert; ANGLE ist in Grad angegeben. Die anderen Geometriewörter sind in Mikrometern angegeben. HAND ist `right` oder `left`.

## Für Hooks verfügbare Eigenschaften

`properties` (auch `W`) enthält die gesammelten Parameter und die Werte des aktuellen Datensatzes. Prüfen Sie optionale Werte vor der Verwendung. Fehlende Wörter für die Drehtischachsen sind nicht vorhanden; sie haben nicht den Zahlenwert Null. Subtrahieren Sie `OriginX/Y/Z` von Positionen im Absolutmaß, um Ausgaben bezogen auf den Werkstücknullpunkt zu erhalten. Subtrahieren Sie den Nullpunkt nicht von inkrementellen Werten. Die Engine wendet die deklarierten Transformationen des Werkstückkoordinatensystems und der Maschinenachsen vor den Hooks an.

| Eigenschaften | Bedeutung |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Punkt vor dem Datensatz und sein Endpunkt, in mm. Beim Bearbeitungszyklus sind XYZ der Mittelpunkt in XY und das untere Z. |
| `A`, `B`, `C` | Optionale vorgegebene Winkel in Grad. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Mittelpunktobjekt im Absolutmaß `{I,J}`, `{I,K}` oder `{J,K}`; Ebene `XY`, `XZ`, `YZ`; Richtung `CW` oder `CCW`. |
| `FeedRate` | Vorschub in mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identität und Geometrie des Werkzeugs. Der Eckenradius ist nur enthalten, wenn er positiv ist. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | Drehzahl (RPM); optionale `reverse`-Anforderungen an die Arbeitsspindel; optionale `radial`-Bearbeitung mit angetriebenem Werkzeug. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Index der Nullpunktverschiebung oder altes G-Wort und Nullpunkt der Aufspannung in mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Grenzen des Rohteils und Störkreisradius beim Drehen in mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Buchstaben der umgekehrten X/Y-Achsen; Gierwinkel des Werkstückkoordinatensystems in Grad; Rotationsmodus `bake` oder `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Kühlschmierstoff-Anforderung, Aktion am Abschnittsende und Name der nächsten Aufspannung bei einem Wechsel der Aufspannung. Ein nicht angegebener Kühlschmierstoff bedeutet Flutkühlung; eine nicht angegebene Aktion bedeutet Fortfahren. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Höhen des Abschnitts in mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identität und Kommentare; die Drehmaschinen-Orientierung 1–9 legt für die betreffenden Drehabschnitte auch den Bezugspunkt der Schneidenecke fest. |
| `command` | Name des Bewegungs- oder Lebenszyklusereignisses. |
| `Advance`; `From`, `To`; `Tolerance` | Vorschubweg beim Laden in mm, Übergabestationen, Messtoleranz in mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Seite, Radius in mm und `control` oder `wear`. |
| `CycleType`, `TappingMode` | Zweck des Bearbeitungszyklus; FLOATINGTAP wird zu `TAP` mit `floating`, während TAP `rigid` verwendet. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Höhen für Rückzug und Eintauchen des Bearbeitungszyklus, Zustelltiefe beim Tieflochbohren in mm, Verweilzeit in Sekunden, Vorschub; der Vorschub alter Bearbeitungszyklen kann den Wert „null“ (kein Wert) haben. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Vorschub und tiefstes Z der aufgelösten Kette; seitlicher Versatz beim Feinbohren. Diese Angaben können den Wert „null“ (kein Wert) haben, wenn sie nicht verfügbar sind. |
| `LinearMovementIncludeOpts` | `{L:[1]}` beim Eintauchen. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Endpunkt und Maße des Gewindezyklus. Winkel in Grad, Längen in mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Boolesche Werte des Gewindezyklus. Ein vorangehender PARAM kann auch ChipBreakDips benennen. |
| `SetWorkOffset` | Ziel des Messtaster-Ergebnisses: **0-basiert**, 0–5 für G54–G59; -1 setzt keines. Dies unterscheidet sich von WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Nomineller Auslösepunkt beim Antasten mit dem Messtaster in mm, Antastvorschub in mm/min und Messindex (-1 für keinen). Auch die geschützte Positionierung des Messtasters verwendet Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Inkrementelles Zurückfahren beim Rückzug des Messtasters in mm. Sein EXPECT-Punkt aktualisiert die Position der Engine. |
| `Axes` | Array der Messtaster-Ergebnisse aus `{Axis, Expected, Measures}`: Achsbuchstabe, erwartete Koordinate in mm und Messindizes. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Schnittfugenbreite in mm; `control`/`computer`; optionale Höhen in mm und Verzögerung in Sekunden; `auto`/`stated`; umgekehrte Richtung. Wird bei ENDSECTION gelöscht. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | ID der Brennerkontur, `outer`/`inner`/`open`, optionale übergeordnete Kontur und Vorschubfaktor. |
| `EdmCondition`, `WireSide` | ID der Bearbeitungsbedingung des Drahts und Kommentar `die`/`punch`. Drahtbewegungen beschreiben die Werkzeugbahn der Drahtmitte. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Bedingung beim Senkerodieren, Pickup in mm, Art und Radius der Orbitalbewegung der Elektrode. Der aktuelle Postprozessor für das Senkerodieren lehnt eine Orbitalbewegung ab. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Winkel für das Konischschneiden in Grad, Versatz der oberen Führung in mm oder Beschreibung der 4-Achs-Paarung. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Konischschneiden mit Winkelwort: `angle`, `mitre`/`cone`, programmierte Ebene Z, vorzeichenbehafteter Winkel. Diese Angaben ersetzen gegebenenfalls U/V. |

## Globale Variablen und Hilfsfunktionen des Prelude

`currentPosition` ist die `{X,Y,Z}`-Position vor dem aktuellen Bewegungsdatensatz. `program` enthält `{number, numbered, comment}`; `programNumber` ist dieselbe Nummer. Die Standardnummer ist 1; der Standardkommentar ist leer. `programTools` ist ein Array aus `{number, name, diameter, kind}` für Header. `postOptions` enthält die Auswahl des Hosts und die aufgelösten deklarierten Optionen. Verwenden Sie `postOptions.Units` (standardmäßig `mm`) für die Einheit des Programms. Teilen Sie für die Ausgabe in Zoll Längen und Vorschübe durch 25.4 und schreiben Sie den Einheitenmodus vor der ersten Bewegung. `machine.units` beschreibt die eigenen Einheiten der Maschinendatei.

`machine` liefert Name/Modell, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` und `safeRetractZ`. Maschinenart und EDM-Angaben sind enthalten, wenn sie zutreffen. Eine unbekannte Rückzugshöhe hat den Wert „null“ (kein Wert, nicht die Zahl Null). Gehen Sie nie davon aus, dass Z0 der Maschine sicher ist. Die RTCP-Ausgabe erfordert die geometrische Unterstützung der Maschine.

| Hilfsfunktion | Verhalten |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | An eine noch offene Zeile anhängen. writeWord ignoriert null, undefined und leere Zeichenketten. |
| `writeln(s)` | Text anhängen und die offene Zeile ausgeben, wenn sie nicht leer ist. |
| `writeBlock(...parts)` | Eine offene Zeile ausgeben, nicht leere Teile mit Leerzeichen verbinden und einen NC-Satz ausgeben. |
| `writeAddress(letter, value, dp)` | Einen Buchstaben und eine formatierte Zahl anhängen; die Werte null/undefined werden ignoriert. Es wird kein Leerzeichen hinzugefügt. |
| `writeComment(s)` | Klammern ausgeben; eingebettete Klammern und Steuerzeichen durch Leerzeichen ersetzen. |
| `writeBlankLine()`; `linesWritten()` | Eine Leerzeile ausgeben; die offene Zeile ausgeben und die Anzahl der Ausgabezeilen zurückgeben. |
| `getProperty(k)`; `setProperty(k,v)` | Das aktuelle Eigenschaftenobjekt lesen oder ändern. |
| `message(s)` | Eine Warnung hinzufügen. Sie gibt keinen NC-Text aus und blockiert das Schreiben durch die App. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Feste Dezimalstellen, nachgestellte Nullen werden entfernt; standardmäßig 3 Dezimalstellen. Ungültige Zahlen werden zu `"0"`; prüfen Sie sie vorher. Diese Funktionen rechnen keine Einheiten um. |
| `formatFeed(v)` | Einen positiven, endlichen Vorschub auf eine ganze Zahl runden; ungültige oder nicht positive Werte werden zu `"0"`. |
| `setLanguageVersion(v)` | Wird akzeptiert und ignoriert. |
| `explain(...words)` | Erläuterungskommentar oder leerer Text, wenn Explain ausgeschaltet ist. Akzeptiert auch ein einzelnes Array. Der Postprozessor muss ihn anhängen. |
| `rotaryRate(letter)` | Vorschubgrenze der Drehtischachse der Maschine, ersatzweise die Eilganggrenze, in Grad/min; 0, wenn nicht angegeben. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Den Vorschub anhand der linearen Länge in mm und der `[degrees, degrees/min]`-Paare begrenzen. Der Modus ist `composite` oder `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Für die ausgegebene Geometrie `{feed,capped}` oder `{refuse:text}` zurückgeben. prev enthält die vorherigen Winkel; step und Ursprung beschreiben die Rundung der Ausgabe. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Den gerundeten Vorschub in mm/min zurücklesen; ein vorsichtig gerundetes, begrenztes F-Wort erzeugen oder leeren Text unterhalb des nutzbaren Minimums. |

Die Engine verwaltet den Ausgabepuffer `OUT`, die ausstehende `LINE` und das Warnungs-Array `MESSAGES`. Verwenden Sie die Hilfsfunktionen, statt diese Puffer direkt zu ändern. Das standardmäßige `onComment` gibt Text unverändert aus. Die Standard-Hooks für Bauteile schreiben Kommentare; das standardmäßige `onProbe` schreibt die Toleranz als Kommentar. Diese Standardvorgaben implementieren weder einen Zuführer noch eine Stationsübergabe noch ein Messprotokoll.

Hängen Sie nicht von Zeit oder Zufall ab. Gleiche Eingaben müssen gleiche Ausgaben erzeugen. Hooks haben begrenzte Budgets für Schleifen, Rekursion, Stack und Ausgabe. Das Überschreiten einer Grenze ist ein Fehler und keine Erlaubnis, ein unvollständiges Programm zu veröffentlichen.

## Ablehnungen: Ursache und Abhilfe

Die App prüft das Dokument, bevor sie einen Postprozessor ausführt. Sie weist auch jede Warnung der Engine zurück. Bei einer Ablehnung lässt sie eine vorhandene Ausgabedatei unverändert. Das eigenständige Werkzeug verhält sich bei Warnungen anders, wie unten beschrieben. Meldungen können vor dem Text in dieser Tabelle den Namen des Arbeitsgangs, der Aufspannung, der Maschine oder des Postprozessors enthalten. Lesen Sie diese Namen, um die betroffene Einstellung zu finden.

| Meldungstext oder kennzeichnende Wörter | Ursache und Abhilfe |
|---|---|
| `no operations to post` / `every operation is suppressed` | Erstellen Sie einen Arbeitsgang oder nehmen Sie einen in das Programm auf. |
| `fix the tool before posting` | Fehlendes oder ungeeignetes Werkzeug. Wählen Sie vor der Generierung ein gültiges Werkzeug. |
| `no toolpath yet - generate it first` | Generieren Sie den genannten Arbeitsgang. |
| `inputs moved since generation - regenerate before posting` | Eine Eingabe hat sich geändert. Generieren Sie den Arbeitsgang neu und überprüfen Sie ihn. |
| `post blocked -`, gefolgt von Problemen aus der Überprüfung | Beheben Sie das genannte Problem: Konturverletzung, Kollision, Grenze, Spannmittel, Kontrolle oder Aufspannung. Siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md). |
| Maschinenart und Postprozessor passen nicht zusammen; `serves` | Wählen Sie einen Postprozessor für die tatsächliche Maschinenart. Ein eigener Postprozessor muss die Maschinenarten angeben, die er implementiert. |
| Programmeinheit / `programUnits` | Wählen Sie eine unterstützte Programmeinheit oder einen für diese Einheit getesteten Postprozessor. |
| `EndUnits` / `endUnits` | Entfernen Sie den angeforderten Einheitenwechsel am Ende oder verwenden Sie einen Postprozessor, der ihn implementiert. |
| `Explain G-code is on` | Deaktivieren Sie Explain oder implementieren Sie eine unterstützte Kommentarform. Korrigieren Sie ein ungültiges commentMax oder eine ungültige Erläuterungstabelle. |
| `does not declare coolantModes` | Verwenden Sie Flood oder einen Postprozessor, der das angeforderte Kühlmittel liest. Ein fehlender Kühlmittelcode der Maschine muss ebenfalls korrigiert werden. |
| `does not declare afterModes` | Verwenden Sie Continue, wählen Sie einen geeigneten Modus unter Between setups oder verwenden Sie einen Postprozessor, der den erforderlichen Stopp bzw. die Fahrt zum Referenzpunkt schreibt. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` oder `millSpindleReverse` | Der Postprozessor kann das angeforderte Verhalten von Arbeitsspindel/Gewinde nicht ausdrücken. Wählen Sie einen getesteten Postprozessor, der es unterstützt; fügen Sie nicht nur ein Flag hinzu. |
| `floatingTapping is not declared` / Verschiebung oder Fähigkeit beim Feinausbohren | Verwenden Sie einen Postprozessor, der diesen Bearbeitungszyklus implementiert. Überprüfen Sie beim Feinausbohren die erzeugte seitliche Verschiebung. Der Fanuc-Postprozessor schreibt `G76` mit `Q` nur, wenn die Maschinendatei `spindle.orientation: true` und `spindle.fine_bore_shift` angibt (`+X`, `-X`, `+Y` oder `-Y`, so wie es der Parameter Nr. 5101 der CNC-Steuerung festlegt) und die Verschiebung des Arbeitsgangs in dieser Richtung liegt. |
| `does not declare tapChipBreak` | Verwenden Sie den Fanuc-Postprozessor mit aktivierter Option **Rigid tap M29 before G84** oder wählen Sie den einfachen Bearbeitungszyklus für den Gewindebohrer. Fügen Sie nicht nur das Flag hinzu: Die CNC-Steuerung muss die Arbeitsspindel und den Vorschub synchron halten, während der Gewindebohrer herausfährt. |
| `work offset … is not a work offset number` | Legen Sie eine ganzzahlige Nullpunktverschiebung von 1 bis 1000 fest, vorbehaltlich der Grenze des Postprozessors. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Wählen Sie eine Nullpunktverschiebung, die CNC-Steuerung bzw. Postprozessor unterstützen, oder verwenden Sie einen Postprozessor, der sie unterstützt. |
| `axisInversion` / `probeAxisInversion` / Ablehnung wegen invertierter Achse | Verwenden Sie einen Postprozessor, der für die tatsächliche Achskonfiguration getestet wurde. Korrigieren Sie eine nicht unterstützte Definition einer Maschinenachse. |
| `WcsRotation Control` / `wcsRotation` | Verwenden Sie Bake into XY oder eine unterstützte Steuerung und einen unterstützten Postprozessor. Die Drehung durch die CNC-Steuerung kann nicht mit invertierten Achsen kombiniert werden. |
| `on a rotated work offset is not supported` | Verwenden Sie für das genannte Verhalten beim Antasten, bei EDM, beim Gewindeschneiden, mit angetriebenen Werkzeugen, mit dem Drehtisch oder bei Bögen außerhalb der XY-Ebene eine nicht gedrehte Aufspannung. |
| `does not define onRadiusCompensation` | Verwenden Sie die Korrektur durch den Computer oder implementieren Sie die Korrektur-Hooks der CNC-Steuerung und sichere Anfahrwege und Abfahrwege. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` oder `onProbeResult` | Verwenden Sie einen Postprozessor mit dem erforderlichen geschützten Antastprotokoll. Ein einfacher Vorschub ist kein sicherer Ersatz. |
| `wireEdm` / `does not serve a sinker EDM` | Wählen Sie den richtigen EDM-Postprozessor und geben Sie dessen Daten zu Maschinenbedingungen bzw. Codes an. |
| Warnung zu Brenner/Header/Kontur | Korrigieren Sie den Datenstrom: ein Header, zusammenpassende ON/OFF-IDs, kein Eilgang bei gezündetem Brenner und kein gezündeter Brenner am Abschnitts- oder Programmende. Implementieren Sie beide Brenner-Hooks. |
| `post blocked - … warning(s)` | Prüfen Sie jede Warnung, einschließlich WARN im Datenstrom und Meldungsaufrufen des Skripts. Beheben Sie die Ursache und führen Sie den Postprozessor erneut aus. |
| `post engine:` / Skriptfehler / Parse-Fehler | Korrigieren Sie die genannte Quellzeile, den Eingabedatensatz, die Option oder die Maschinendaten. |
| `post output line limit exceeded` / Schleifen- oder Rekursionsgrenze | Entfernen Sie die außer Kontrolle geratene Expansion oder Rekursion. Verwenden Sie keine unvollständige Ausgabe. |

Postprozessoren können auch wegen steuerungsspezifischer Grenzen ablehnen: Drehzahl, sicherer Rückzug, Sicherheitsabstand, Vorschub im Festzyklus, Unterstützung für das Gewindebohren oder EDM-Bedingung. Nutzen Sie die genannte Angabe, um die Maschine oder den Arbeitsgang zu korrigieren. Behalten Sie eine Ablehnung bei, solange das Verhalten der Steuerung unbestätigt ist.

## Einen Postprozessor eigenständig ausführen

Bauen Sie aus einem Quellcode-Checkout nur das eigenständige Werkzeug:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Bei installierten Builds kann `post` direkt aufgerufen werden (`post.exe` unter Windows). Fügen Sie `--machine path/to/machine.mch` hinzu, um Maschinendaten bereitzustellen. Fügen Sie für deklarierte Optionen das wiederholbare `--option key=value` hinzu; das Werkzeug prüft Schlüssel, Typ und Bereich. `--units` akzeptiert nur `mm` oder `inch`. `--program <n>` legt die Programmnummer des O-Worts fest (1 bis 99999) und `--comment <text>` den Programmkommentar in der Zeile des O-Worts. Zum Beispiel ergibt `--option airTest=true` ein Haas-Testprogramm für den Luftschnitt. Die drei Positionspfade sind immer Skript, Eingabedatenstrom, Ausgabeprogramm.

Lesen Sie `example.nc`, die Warnungsliste und `trace.txt`. Ein Trace-Block nennt den Eingabedatensatz und die Zeilen, die er erzeugt hat. Ein gefilterter Datensatz meldet `(no output)`; Header- und Endblöcke haben keinen Datensatzindex. JavaScript-Diagnosen bezeichnen `user.cps` mit bei 1 beginnenden Quellpositionen.

**Dieses Werkzeug führt die Prüfschranke für das Dokument nicht aus.** Es schreibt die Ausgabe und meldet Erfolg, auch wenn die Engine Warnungen ausgibt. Es gibt eine Ausnahme: Wenn `onCommand` einen Datensatz gefiltert hat, schreibt das Werkzeug kein Programm und meldet einen Fehlschlag. `--allow-swallowed` schreibt das unvollständige Programm; eine verschluckte Bewegung bleibt weiterhin am zuletzt geschriebenen Punkt, und ein verschluckter Bearbeitungszyklus beginnt weiterhin an der Bohrung. Warnungen gehen an stderr oder, falls angegeben, an `--log`, auch bei diesem Fehlschlag, und der Trace wird ebenfalls geschrieben. Ein Protokoll wird nur geschrieben, wenn Warnungen vorliegen, daher kann ein altes Protokoll veraltet sein; verwenden Sie für jeden Lauf neue Pfade. Parse-, Skript-, Options- und Dateifehler führen zu einem Fehlschlag. Das Werkzeug schreibt das Programm, das Protokoll und den Trace in eine temporäre Datei neben dem Ziel und benennt sie dann über das Ziel um. Wenn ein Schreibvorgang fehlschlägt, nennt der Fehler die Datei, und ein Programm, das bereits unter diesem Pfad vorhanden war, bleibt, wie es war: Unter seinem Namen bleibt kein halb geschriebenes Programm zurück. Senden Sie diese Debug-Ausgabe nicht als überprüftes Programm an eine Maschine.

## Kleines vollständiges Beispiel

Dieser Postprozessor erzeugt einen Text-Trace, keinen lauffähigen G-Code. Er lehnt andere Bewegungsarten absichtlich ab, damit ein nicht unterstützter Datensatz sichtbar bleibt. Speichern Sie ihn als `example.cps`:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Speichern Sie dies als `example.cnc` und führen Sie den obigen Befehl aus:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Die Ausgabe besteht genau aus diesen vier Zeilen, die jeweils mit einem Zeilenumbruch enden:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
