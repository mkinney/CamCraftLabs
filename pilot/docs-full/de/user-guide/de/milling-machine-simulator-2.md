> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Testen in Milling Machine Simulator 2

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Das Spiel Milling Machine Simulator 2 hat eine "Five-axis CNC mill" (Fünfachs-CNC-Fräsmaschine): eine horizontale Fräsmaschine in der Bauart einer Grob G550. CamCraft hat eine Maschinendatei dafür und gibt die Programme für sie mit dem Fanuc-Postprozessor aus. Diese Anleitung erklärt Ihnen, wie Sie ein Programm mit dem Postprozessor ausgeben, wie Sie es zum ersten Mal im Spiel ausführen und was Sie prüfen müssen. Die Arbeit läuft unter dem Issue #7522. Teilen Sie uns dort mit, was Sie sehen.

CamCraft wurde noch nicht mit dem Spiel erprobt. Behandeln Sie jedes Programm als ungetestet, bis Sie das Luftschnitt-Paket unten ausgeführt haben.

## Die Maschine

- **Maschinendatei:** `Horizontal 5-axis A/B (G550-style, MMS2)` in der Maschinenbibliothek (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Achsen:** Die Arbeitsspindel ist horizontal und liegt entlang Z. X ist horizontal, Y zeigt nach oben. Der Maschinentisch sitzt auf einem Schwenkarm (A, um X, -45 bis +225 deg). Der Rundtisch (B) sitzt auf dem Arm, fährt mit ihm mit und dreht endlos.
- **Bei A0 B0 zeigt der Maschinentisch nach oben.** B dreht dann um die senkrechte Linie (Y). Bei A90 zeigt die Tischfläche zur Arbeitsspindel.
- **Verfahrwege:** X 510, Y 825, Z 1350 mm (die Zahlen, die das Spiel anzeigt).
- **CNC-Steuerung:** G-Code im Fanuc-Stil mit 5-Achs-Werkzeugmittelpunktsteuerung (`G43.4`). Das Programm gibt die Position der Werkzeugspitze bezogen auf den Werkstücknullpunkt an, und die CNC-Steuerung dreht A und B und verfährt X, Y und Z so, dass die Spitze auf der Werkzeugbahn bleibt. Das Spiel setzt den Werkstücknullpunkt bei A0 B0.

Werte, die nicht bekannt sind, sind in der Maschinendatei mit EXAMPLE gekennzeichnet oder nicht angegeben (siehe „Offene Fragen“).

## Den Auftrag in CamCraft einrichten

1. **Maschine:** Wählen Sie `Horizontal 5-axis A/B (G550-style, MMS2)` für die Aufspannung. Ihr Postprozessor ist `Fanuc`.
2. **Postprozessor-Option:** Setzen Sie in den Optionen des Fanuc-Postprozessors (Gruppe "Behavior") **Tool offset words** auf **Mounted tool**. Das Spiel übernimmt die Länge und den Radius des Werkzeugs in der Arbeitsspindel, daher schreibt der Postprozessor dann `G43`, `G43.4` und `G41`/`G42` ohne `H`-Wort und ohne `D`-Wort. Mit dieser Option lehnt der Postprozessor die Verschleißkorrektur ab: Das Spiel wendet den vollen Werkzeugradius an. Über die Befehlszeile: `--option toolOffsetWords=mounted`.
3. **Werkstücknullpunkt (WCS):** X, Y und Z des Programms müssen bei A0 B0 mit denen des Spiels übereinstimmen. Drehen Sie das Werkstückkoordinatensystem der Aufspannung so, dass:
   - X des Werkstückkoordinatensystems entlang X der Maschine verläuft (von links nach rechts, wenn Sie zum Maschinentisch blicken);
   - Y des Werkstückkoordinatensystems nach oben aus der Fläche des Maschinentischs heraus zeigt (bei einem Bauteil, das mit Z nach oben modelliert ist, ist Y des Werkstückkoordinatensystems das +Z des Modells);
   - Z des Werkstückkoordinatensystems vom Bauteil zur Arbeitsspindel zeigt (horizontal).

   Prüfen Sie das Achsendreibein des Werkstückkoordinatensystems im Ansichtsfenster, bevor Sie den Postprozessor ausführen. Die obere Fläche eines Bauteils wird dann bei A90 erreicht. Ein 3-Achs-Arbeitsgang bei A0 B0 bearbeitet die Fläche des Bauteils, die zur Arbeitsspindel zeigt.
4. **Nullpunkt:** Legen Sie den Nullpunkt des Werkstückkoordinatensystems nach Möglichkeit auf die B-Achse (die Mitte des Rundtischs), zum Beispiel in die Mitte der oberen Fläche des Rohteils. Die eigene Prüfung von CamCraft für das Teilen setzt voraus, dass die Linien A und B durch den Nullpunkt verlaufen. Die Ausgabe mit `G43.4` hängt nicht davon ab: Das Spiel hält die Spitze relativ zu dem Werkstücknullpunkt, den Sie setzen.

## Postprozessor

Führen Sie den Postprozessor wie gewohnt aus und speichern Sie das Programm als `.nc`-Datei. Das Programm:

- beginnt mit `%` und einer `O`-Nummer und schreibt `G21` (mm);
- schaltet `G43.4` vor der ersten geschwenkten Bewegung ein und schreibt A und B in `G00`/`G01`-Sätze; der Vorschub ist in mm/min angegeben (`G94`);
- schreibt die Winkel A und B der Maschine (ein positives A dreht die Fläche des Maschinentischs zur Arbeitsspindel, siehe „Offene Fragen“);
- lässt B über 360 deg hinausgehen: B nimmt den kürzesten Weg vom letzten Winkel aus, sodass ein Durchgang über B 180 hinweg bis 190 weiterläuft und nicht auf -170 zurückgeht;
- hebt zwischen den Arbeitsgängen Z mit `G91 G28 Z0` an und dreht A und B auf null Grad zurück. Steht B zu diesem Zeitpunkt auf 270 oder 360, dreht es bei angehobenem Z um diesen Betrag zurück.

In den folgenden Fällen verweigert CamCraft die Ausgabe durch den Postprozessor und nennt den betreffenden Punkt beim Namen:

- ein A außerhalb von -45..225 deg;
- ein Schnitt, bei dem sich A oder B um viel mehr drehen würde, als sich seine Werkzeugachse ändert. Dies geschieht nahe A90, wo B keine Bedeutung hat: Führt eine Werkzeugbahn über die Mittellinie des Maschinentischs, während das Werkzeug entlang dieser Linie liegt, muss B dort eine halbe Umdrehung ausführen. Teilen Sie die Werkzeugbahn oder schwenken Sie das Werkzeug von der Senkrechten weg;
- ein geschwenkter fester Bearbeitungszyklus (`G81`-`G89` unter `G43.4`).

## Im Spiel laden

Kopieren Sie die `.nc`-Datei in den Ordner, aus dem das Spiel seine Programme liest, und öffnen Sie sie auf der Fünfachs-Fräsmaschine. Das Spiel zeigt die NC-Sätze auf seinem Bildschirm an.

## Der erste sichere Test: das Luftschnitt-Paket

Verwenden Sie zuerst die Programme in `docs/tester-kits/horizontal-ab-5axis-mms2/`. Sie halten die Spitze mindestens 10 mm von einem Würfel mit 100 mm entfernt und führen nie einen Schnitt aus. Lesen Sie in der README dieses Ordners, was jedes Programm tut.

1. Setzen Sie einen Würfel mit 100 mm auf den Maschinentisch, zentriert auf der B-Achse. Verwenden Sie ein Werkzeug mit höchstens 10 mm Durchmesser und 80 mm Länge.
2. Setzen Sie bei A0 B0 G54 auf die Mitte der oberen Fläche des Würfels. **Setzen Sie für den ersten Lauf G54 Y 100 mm höher als die Fläche.** Alles läuft dann 100 mm über dem Würfel ab.
3. Führen Sie `indexed_faces.nc` im **Einzelsatz** mit **niedrigem Vorschub- und Eilgang-Override** aus, falls das Spiel diese Funktionen hat. Beobachten Sie jeden Satz, bevor Sie den nächsten starten.
4. Wenn der erste Lauf gut ist, setzen Sie G54 Y wieder zurück auf die Fläche und führen Sie das Programm erneut aus. Führen Sie dann `tcp_cone.nc` auf dieselbe Weise aus.

## Was zu prüfen ist

- **Das Programm wird geladen.** Teilen Sie uns mit, ob das Spiel `%`, die Zeile `O0001`, `G43 Z200.` ohne `H` oder irgendeinen anderen NC-Satz ablehnt. Geben Sie die Zeile an.
- **Richtung +A.** Beim ersten `A90.`-Satz muss sich die Fläche des Maschinentischs zur Arbeitsspindel drehen. Dreht sie sich weg, stoppen Sie: Das A-Vorzeichen der Maschinendatei ist für das Spiel falsch.
- **Richtung +B.** In `indexed_faces.nc` bringt der `B90.`-Satz die Fläche des Würfels, die bei +X war (bei A0 B0), zur Arbeitsspindel. Kommt die Fläche -X, ist das B-Vorzeichen falsch.
- **Werkzeugmittelpunktsteuerung.** In `tcp_cone.nc` muss die Spitze an einem Punkt bleiben, während sich A und B drehen. In `indexed_faces.nc` müssen die vier Quadrate über der oberen Fläche (B0, B90, B180, B-90) an derselben Stelle des Würfels liegen.
- **B läuft weiter.** B steigt bei den Seiten bis 270 und beim Kegel bis 360. Es darf bei 180 nicht umkehren.
- **Keine Kollision.** CamCraft hat den Werkzeugkörper nur gegen den Würfel geprüft. Die Form des Schwenkarms, des Maschinentischs oder des Gehäuses der Arbeitsspindel kennt es nicht. Beobachten Sie diese, wenn A in Richtung -45 und in Richtung 90 schwenkt.

## Was CamCraft hier nicht prüft

- `camcraft-sim` kann keine Programme mit A- und B-Wörtern lesen, daher läuft die Rohteilsimulation mit ihnen nicht. Die Tests des Tester-Kits prüfen den Werkzeugkörper mit ihrem eigenen Modell gegen den Würfel.
- Die Maschinenprüfung von CamCraft beurteilt den A-Verfahrweg, den Gelenkzweig jeder Bewegung sowie X, Y und Z so, wie das Programm sie angibt (die Position der Spitze bezogen auf den Werkstücknullpunkt). Die Positionen der Schlitten unter `G43.4` beurteilt sie nicht: Das Spiel rechnet die Spitze in Schlittenpositionen um, und CamCraft weiß nicht, wo die Drehzentren liegen. Ein Programm, das die Prüfung besteht, kann im Spiel trotzdem eine Schlittengrenze erreichen.

## Offene Fragen

Beantworten Sie sie unter #7522. Jede Antwort ändert die Maschinendatei, und manche ändern das Programm.

1. Wo liegt die Linie der A-Achse vom Maschinennullpunkt aus, und wo ist die Mitte des B-Maschinentischs? Wie hoch liegt die Tischoberseite über der B-Mitte?
2. In welche Richtung dreht sich der Maschinentisch bei +A und bei +B?
3. Wie hoch sind die Eilganggeschwindigkeiten und der höchste Vorschub von X, Y, Z (mm/min) sowie von A und B (deg/min)?
4. Wo findet der Werkzeugwechsel statt? Wo ist Maschinen-Z0: Ist es die Rückzugsposition, weg vom Maschinentisch?
5. Wird ein `H`-Wort bei `G43`/`G43.4` und ein `D`-Wort bei `G41`/`G42` vom Spiel abgelehnt oder ignoriert?
6. Beginnt die B-Anzeige bei 360 deg wieder von vorn, oder behält sie einen Wert über mehrere Umdrehungen (zum Beispiel 720)?
7. Wie hoch ist die höchste Spindeldrehzahl, und wie viele Werkzeugplätze gibt es?
8. Akzeptiert das Spiel `%` und die Zeile mit der `O`-Nummer am Anfang des Programms?

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28de%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28de%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
