+++
title = "Fehlerbehebung"
description = "Suchen Sie die angezeigte Meldung und erfahren Sie, was sie bedeutet und wie Sie das Problem beheben."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Diese Seite ist danach geordnet, was Sie sehen. Suchen Sie die Meldung (oder ihren Anfang; die Teile in spitzen Klammern werden mit Ihrem Arbeitsgang, Werkzeug oder Ihren Zahlen ausgefüllt), lesen Sie, was sie bedeutet, und folgen Sie dann der Abhilfe. Die Regeln hinter den Ablehnungen finden Sie unter [Eine Ablehnung lesen](@/guide/reference/refusals.md).

## Die App öffnet kein Fenster

### `no GPU adapter could render to this window`

**Bedeutung.** CamCraft zeichnet mit der Grafikkarte, und keiner der ausprobierten Adapter konnte in das Fenster ausgeben. Die Meldung führt anschließend auf, was ausprobiert und was übersprungen wurde.

**Ursachen.** Ein veralteter oder fehlender Grafiktreiber; ein Remotedesktop oder eine virtuelle Maschine ohne GPU; ein Treiber, der nur mit einem einzigen Grafik-Backend funktioniert.

**Abhilfe.**
1. Aktualisieren Sie den Grafiktreiber und starten Sie die App erneut.
2. Wählen Sie ein Backend: Starten Sie CamCraft mit `--gpu-backend dx12`, `metal`, `vulkan` oder `gl`, oder setzen Sie die Umgebungsvariable `CAMCRAFT_GPU_BACKEND` auf eines davon. Die Befehlszeilenoption hat Vorrang vor der Variablen.
3. Wenn eine Karte die falsche ist, nennen Sie die gewünschte mit `--gpu <part of its name>` (oder `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Bedeutung.** Das angeforderte Backend ist keines der vier. CamCraft lehnt es ab und nennt dabei seinen Namen, statt stillschweigend ein anderes zu wählen.

**Abhilfe.** Korrigieren Sie die Schreibweise in `--gpu-backend` oder `CAMCRAFT_GPU_BACKEND`. Eine Befehlszeilenoption ohne Wert (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) wird genauso abgelehnt: Geben Sie ihr einen Wert.

## Der Desktop friert ein oder startet neu, wenn CamCraft geöffnet wird (Linux, zwei GPUs)

**Bedeutung.** Sie haben mehr als eine Grafikkarte, und CamCraft hat sein Fenster auf einer dedizierten Karte gezeichnet, an der kein Monitor angeschlossen ist, während Ihre Monitore an der anderen Karte hängen (oft der im Prozessor integrierten). Manche Wayland-Desktops können das Bild von einer Karte, die keinen Monitor ansteuert, nicht übernehmen. Beobachtet wurde das mit KDE Plasma 6.8 und einer Intel-Arc-Karte auf einem Desktop-Rechner: Der Desktop protokolliert `Vulkan device lost` und kann abstürzen, wodurch alle offenen Fenster geschlossen werden. Andere Programme auf derselben Karte verursachen dasselbe, zum Beispiel `vkcube`. Die Ursache sind also der Desktop und der Grafiktreiber, nicht CamCraft.

Das Protokoll (`camcraft.log`) gibt an, welche Karte verwendet wurde. Wenn eine zweite Karte verfügbar war, enthält es außerdem eine Zeile, die mit `gpu: drawing on the discrete` beginnt.

**Abhilfe.** Wählen Sie die Karte, an der Ihre Monitore angeschlossen sind:
1. Starten Sie CamCraft mit `--gpu <part of its name>`, zum Beispiel `--gpu "UHD Graphics 630"`, oder setzen Sie `CAMCRAFT_GPU` auf denselben Text. Die Namen stehen in den `gpu: seen`-Zeilen des Protokolls.
2. Oder führen Sie es über X11 statt Wayland aus, wobei die dedizierte Karte beibehalten wird: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## GPU-Berechnung fällt auf die CPU zurück

Das Protokoll kann `uncaptured GPU error` oder `GPU compute device lost` melden. Das gemeinsam genutzte Rechengerät bleibt dann für die restliche Laufzeit des Prozesses deaktiviert. CamCraft behält die erste Fehlerursache, protokolliert sie einmal und verwendet für spätere Berechnungen der Schnitte am Rohteil den CPU-Weg. Es erstellt das ausgefallene Rechengerät nicht wiederholt neu.

Um mit deaktivierter GPU-Berechnung zu starten, setzen Sie `CAMCRAFT_GPU_COMPUTE=off`, bevor Sie CamCraft starten. Damit wird nicht der Adapter ausgewählt, der das Fenster zeichnet. Ein Rückfall der Berechnung auf die CPU ist keine Wiederherstellung nach jedem Ausfall des Grafiktreibers: Wenn das Fenster nicht dargestellt werden kann, befolgen Sie die oben stehenden Schritte zur Fehlerbehebung beim Fenster. Der Rückfall auf die CPU umgeht weder die Verifizierung noch belegt er die Sicherheit der Maschine.

## NC-Ausgabe

All diese Meldungen erscheinen im Fenster **Post refused**; es wurde nichts in die Datei geschrieben.

### `no operations to post`

**Bedeutung.** Das Dokument enthält keinen Arbeitsgang, der ausgegeben werden kann.

**Abhilfe.** Fügen Sie einen Arbeitsgang hinzu, generieren Sie ihn und führen Sie den Postprozessor erneut aus.

### `no operations to post: every operation is suppressed`

**Bedeutung.** Es gibt Arbeitsgänge, aber jeder einzelne ist abgeschaltet, sodass das Programm leer wäre.

**Abhilfe.** Heben Sie die Unterdrückung der Arbeitsgänge auf, die im Programm enthalten sein sollen.

### `<operation>: no toolpath yet - generate it first`

**Bedeutung.** Der Arbeitsgang wurde nie generiert, daher gibt es nichts für den Postprozessor auszugeben.

**Abhilfe.** Wählen Sie den Arbeitsgang aus, klicken Sie auf **Generate** und führen Sie dann den Postprozessor erneut aus.

### `<operation>: inputs moved since generation - regenerate before posting`

**Bedeutung.** Die Werkzeugbahn des Arbeitsgangs ist veraltet. Modell, Rohteil, Werkzeug, Werkstücknullpunkt oder die Einstellungen des Arbeitsgangs selbst wurden nach dem Generieren geändert. Die Seite des Arbeitsgangs zeigt denselben Zustand als `Stale` mit der Begründung an.

**Abhilfe.** Wählen Sie den Arbeitsgang aus und klicken Sie auf **Generate**. Um alle veralteten Arbeitsgänge zu finden, suchen Sie auf den Seiten der Arbeitsgänge nach `Stale`. Auch ein gleichnamiges Werkzeug, das aus einer Werkzeugbibliotheksdatei geladen wird, lässt die Arbeitsgänge, die es verwenden, veralten: Generieren Sie diese neu.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Bedeutung.** Das Werkzeug, mit dem der Arbeitsgang erstellt wurde, wurde gelöscht, ist kein Werkzeug mehr oder kann für diese Art von Arbeitsgang keinen Schnitt ausführen (die Meldung nennt, was der Arbeitsgang benötigt). Neu generieren würde nicht helfen, daher wird der Postprozessor-Lauf blockiert, und die Meldung nennt den betreffenden Namen.

**Abhilfe.** Öffnen Sie den Arbeitsgang, wählen Sie auf seiner Registerkarte Geometry ein geeignetes Werkzeug aus (oder fügen Sie das Werkzeug erneut hinzu) und klicken Sie erneut auf **Generate**.

### `<operation>: tool <n> is not in the library`

**Bedeutung.** Die Werkzeugnummer des Arbeitsgangs ist nicht in der Werkzeugbibliothek des Dokuments vorhanden.

**Abhilfe.** Fügen Sie das Werkzeug hinzu oder wählen Sie für den Arbeitsgang ein anderes aus, und generieren Sie dann neu.

### `post blocked - <operation>: <n> warning(s): ...`

**Bedeutung.** Die eigenen Prüfungen des Arbeitsgangs haben in seiner Werkzeugbahn etwas Unsicheres gefunden. Die beanstandeten Bewegungen sind im Ansichtsfenster markiert. Die folgenden Zeilen erklären die häufigen Warnungen.

**Abhilfe.** Lesen Sie die Warnungen, korrigieren Sie die Einstellung oder Geometrie, die jede davon nennt, und generieren Sie neu.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Bedeutung.** Die Simulation des gesamten Programms hat festgestellt, dass Material vom Bauteil abgetragen wird, und zwar in einer Anzahl von Rasterzellen, mit Angabe der größten Tiefe und der Stelle.

**Ursachen.** Ein zu kleines oder negatives Aufmaß; ein für eine Ecke zu großes Werkzeug; Rohteil oder Modell falsch zueinander platziert; die Werkzeugbahn eines früheren Arbeitsgangs, die in die Fertigfläche des Bauteils schneidet.

**Abhilfe.**
1. Führen Sie **Simulate** und **Deviate** aus, um zu sehen, wo.
2. Korrigieren Sie den Arbeitsgang, der dort den Schnitt ausführt (prüfen Sie sein Aufmaß, sein Werkzeug und seine Tiefen), und generieren Sie ihn neu.
3. Führen Sie den Postprozessor erneut aus.

### `stock sim did not judge this program: ...`

**Bedeutung.** Die Rohteilsimulation konnte das Programm nicht prüfen, daher kann CamCraft nicht bestätigen, dass es sicher ist. Wenn auch keine andere Prüfung die Arbeitsgänge abdeckt, wird der Postprozessor-Lauf abgelehnt, statt ihn unbeurteilt durchzulassen.

**Abhilfe.** Lesen Sie die Begründung nach dem Doppelpunkt. Typische Gründe sind ein fehlendes Rohteil (siehe den Eintrag `no stock yet` weiter unten) oder ein Arbeitsgang ohne aktuelles Ergebnis: Legen Sie das Rohteil fest, generieren Sie die genannten Arbeitsgänge neu und führen Sie den Postprozessor erneut aus.

### `<operation> carries no generator-time verify verdict`

**Bedeutung.** Die Werkzeugbahn des Arbeitsgangs wurde ohne die Sicherheitsprüfung generiert, die beim Generieren läuft, daher hat nichts sie beurteilt.

**Abhilfe.** Generieren Sie den Arbeitsgang neu.

## Arbeitsgänge veralten nach einem Update

Ein neuer Build kann einen Fehler in einem Werkzeugbahngenerator beheben. Wenn eine solche Korrektur die Werkzeugbahn ändert, wird jede zwischengespeicherte Werkzeugbahn, die ein Projekt vor der Korrektur gespeichert hat, einmal als veraltet angezeigt. Generieren Sie diese Arbeitsgänge erneut, bevor Sie den Postprozessor ausführen. Eine alte fehlerhafte Bewegung kann dann nie unbemerkt durch den Postprozessor ausgegeben werden.

## Warnungen der Verifizierung (Kollisionen)

Diese erscheinen auf der Seite des Arbeitsgangs und im Ansichtsfenster und blockieren den Postprozessor-Lauf.

### `shank/holder at move <n> collides with the uncut stock` (oder `... the part or an island`)

**Bedeutung.** Der Schaft des Werkzeugs oder der Werkzeughalter ragt bei dieser Bewegung in das Material hinein: Das Werkzeug ist für die Tiefe zu kurz, oder der Werkzeughalter ist für den Platz zu breit.

**Abhilfe.** Verwenden Sie ein längeres Werkzeug oder eine größere Auskraglänge (**Tools**, Werkzeughalter und Länge des Werkzeugs), einen schlankeren Werkzeughalter oder eine geringere Zustelltiefe, und generieren Sie neu.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Bedeutung.** Der Werkzeughalter kommt dem Bauteil oder dem Restmaterial näher, als sein Sicherheitsabstand erlaubt.

**Abhilfe.** Wie oben: eine größere Auskraglänge oder ein kleinerer Werkzeughalter.

Auch die NC-Simulation eines externen Programms (eines Programms, das CamCraft nicht generiert hat) liest das Werkzeug so, wie es eingebaut ist: seine Auskraglänge, seinen gezeichneten Hals und den Körper seines Werkzeughalters, beurteilt gegen das Bauteil, nicht als einfachen Zylinder. Ein Bund des Werkzeughalters, der in einem solchen Programm gegen das Bauteil stößt, wird also als Befund der Simulation zum Körper gemeldet und gilt nicht stillschweigend als bestanden.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Bedeutung.** Eine schnelle Bewegung würde durch das Rohteil statt darüber verlaufen. Die Bewegung liegt unter der Ebene des Sicherheitsabstands, oder sie liegt auf dieser Ebene und die Ebene selbst befindet sich innerhalb des Rohteils. Im zweiten Fall trägt der Arbeitsgang außerdem den Hinweis `Clearance in stock: ...` mit den Höhen.

**Abhilfe.** Heben Sie auf der Registerkarte Heights des Arbeitsgangs die Höhe des Sicherheitsabstands auf die Oberkante des Rohteils oder darüber an, und generieren Sie neu. Das Planfräsen des Rohteils auf eine geringere Höhe in einem früheren Arbeitsgang behebt nicht, dass eine Ebene des Sicherheitsabstands innerhalb des Rohteils liegt: Die erste Bewegung des Arbeitsgangs muss weiterhin über das Rohteil in seinem Anfangszustand hinweggehen (siehe den Eintrag zum ersten Eilgang weiter unten).

Die NC-Simulation eines per Postprozessor ausgegebenen oder externen Programms führt die Schnitte am Rohteil in der Reihenfolge des Programms aus und beurteilt jeden Eilgang gegen das Rohteil, das die früheren Bewegungen übrig lassen. So wird auch dort ein Eilgang in noch nicht geschnittenes Rohteil gefunden. Ein Eilgang, den die Prüfung innerhalb ihres Budgets nicht erreichen konnte, wird als "rapid move <n> was not judged (station budget spent)" gemeldet. Das gilt nicht als bestanden.

### `tool meets the part on rapid move <n>`

**Bedeutung.** Das Werkzeug, sein Schaft oder sein Werkzeughalter berührt bei einer schnellen Bewegung das fertige Bauteil. Die Bewegung kann ein Anheben oder ein Absenken sein, nicht nur eine Querbewegung. Dies ist nicht die obige Meldung zum Rohteil: Die Ebene des Sicherheitsabstands kann korrekt sein. Die Diagnose zeigt die Eilgangbewegungen ins Bauteil in einer eigenen Gruppe, getrennt von den Eilgangbewegungen ins Rohteil, jede mit ihrer Bewegungsnummer. MCP `verify` meldet die Art `rapid_in_part`. Der Befund blockiert den Postprozessor-Lauf.

**Abhilfe.** Wählen Sie die genannte Bewegung im Ansichtsfenster aus. Verlegen Sie das Eintauchen oder den Leerweg vom Bauteil weg, erhöhen Sie die Höhe des Rückzugs oder des Sicherheitsabstands oder verwenden Sie eine kürzere oder schlankere Werkzeugbaugruppe. Generieren Sie dann neu.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Bedeutung.** Nach einem Werkzeugwechsel weiß die Maschine nicht, wo das Werkzeug über dem Maschinentisch steht. Es fährt zuerst auf die Höhe des Sicherheitsabstands hinauf oder hinunter und dann in dieser Höhe quer zum Start des Arbeitsgangs. Diese Bewegung kann über jeden beliebigen Bereich des Rohteils oder jede Spannvorrichtung führen. (Der Haas-Postprozessor fährt stattdessen auf die sichere Höhe der Maschine hinauf, wenn die Maschinendatei eine angibt, und kommt am Start des Arbeitsgangs herunter. Die Prüfung ist dieselbe.) Hier liegt die Höhe des Sicherheitsabstands `Z<h>` niedriger als die Oberkante des Rohteils oder einer Spannvorrichtung (`Z<t>`), sodass die Bewegung dagegenfahren könnte. Die Prüfung liest das gesamte Rohteil in seinem Anfangszustand und jede Spannvorrichtung in der Aufspannung, wo immer sie stehen, weil der Ort, von dem das Werkzeug kommt, nicht bekannt ist. Bei einem geschwenkten Arbeitsgang (3+2) werden die Höhen entlang des geschwenkten Werkzeugs gemessen, ausgehend vom Ursprung der geschwenkten Ebene.

**Abhilfe.** Heben Sie auf der Registerkarte Heights des Arbeitsgangs die Höhe des Sicherheitsabstands über `Z<t>` an, und generieren Sie neu. Dies gilt auch für einen Arbeitsgang in einer Tasche, in der ein früherer Arbeitsgang bereits den Schnitt ausgeführt hat: Seine Höhe des Sicherheitsabstands muss weiterhin über der Oberkante des Rohteils in seinem Anfangszustand und über der Oberkante jeder Spannvorrichtung liegen.

Die Ausgabe mit dem Postprozessor und **Verify** werten diese Prüfung erneut aus, und zwar gegen die Spannvorrichtungen und das Rohteil in ihrem jetzigen Stand, ohne Neugenerierung. Eine Spannvorrichtung, die Sie nach Generate hinzufügen oder höher setzen, wird bei der Ausgabe durch den Postprozessor erkannt, und eine Spannvorrichtung, die Sie aus dem Weg der ersten Bewegung verschieben, hält die Ausgabe nicht mehr zurück. Wo diese neue Auswertung nicht abgeschlossen werden kann oder den Maschinentisch nicht beurteilen kann, bleiben die Ergebnisse des letzten Generate bestehen, und die Zeile des Postprozessors sagt dies. Die Seite des Arbeitsgangs zeigt das Ergebnis des letzten Generate, bis der Arbeitsgang erneut generiert wird.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Bedeutung.** Dieselbe Prüfung wie im Eintrag oben, bei einem geschwenkten (3+2) Arbeitsgang. Die Höhen werden entlang des geschwenkten Werkzeugs gemessen. `<h>` ist die Sicherheitsabstandshöhe, wie der Arbeitsgang sie festlegt, und `<t>` ist die höchste Ecke des Rohteils oder einer Spannvorrichtung, auf dieselbe Weise gemessen. Die höchste Ecke liegt auf der Seite, die das Schwenken anhebt; sie kann daher höher liegen als die Oberseite des Rohteils bei aufrecht stehendem Rohteil.

**Abhilfe.** Erhöhen Sie die Sicherheitsabstandshöhe auf der Registerkarte Heights des Arbeitsgangs um mindestens `<d>` mm und generieren Sie neu.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Bedeutung.** Das Werkzeug, der Werkzeughalter oder ein Eilgang trifft einen Maschinenschraubstock, eine Spannpratze oder eine andere Spannvorrichtung in der Aufspannung. Die Prüfung verwendet das Werkzeug so, wie es eingebaut ist: die Auskraglänge, den gezeichneten Hals und den Körper des Werkzeughalters. Die NC-Simulation eines mit dem Postprozessor ausgegebenen Programms beurteilt dieselbe eingebaute Form gegen die Spannvorrichtungen.

**Abhilfe.** Verschieben Sie die Spannvorrichtung auf der Seite Fixtures der Aufspannung oder ändern Sie ihre Größe, oder ändern Sie den Arbeitsgang so, dass er Abstand hält (ein längeres Werkzeug, eine andere Anfahrt), und generieren Sie neu.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Bedeutung.** Die Aufspannung enthält Spannmittel, und die Prüfung gegen die Spannvorrichtungen lief ohne das Gehäuse der Arbeitsspindel, weil die Maschinendatei keine Größe dafür angibt (oder keine Maschine montiert ist: Die Zeile lautet dann "no machine is mounted" (keine Maschine montiert)). Das Werkzeug, der Schaft und der Werkzeughalter wurden geprüft. CamCraft nimmt niemals eine Gehäusegröße an. Der Prüfbericht und die NC-Simulation geben beide diese Zeile aus. Es ist eine Zeile "not judged" (nicht beurteilt), kein Bestehen der Prüfung.

**Abhilfe.** Geben Sie Durchmesser und Länge des Körpers der Arbeitsspindel am Kopf der Maschine an (`body_diameter` und `body_length` in der `.mch`-Datei), oder montieren Sie eine Maschine, die diese angibt, und prüfen Sie erneut. Prüfen Sie bis dahin an der Maschine den Sicherheitsabstand zwischen dem Gehäuse der Arbeitsspindel und den Spannmitteln.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Bedeutung.** Die Aufspannung enthält Spannmittel, und die Maschinendatei gibt nur die Nase der Arbeitsspindel an (`body_nose_only: true`). Die Prüfung gegen die Spannvorrichtungen hat das Werkzeug, den Schaft, den Werkzeughalter und die Nase beurteilt, aber nicht den breiteren Kopf der Arbeitsspindel oberhalb der Nase. Die Dateien für Tormach PCNC 770 und PCNC 1100 geben diese Zeile aus: Tormach veröffentlicht die Größe der Nase dieser Maschinen, aber nicht die vollständige Form des Kopfes. Es ist eine Zeile "not judged" (nicht beurteilt), kein Bestehen der Prüfung.

**Abhilfe.** Prüfen Sie an der Maschine den Sicherheitsabstand zwischen dem Kopf der Arbeitsspindel und hohen Spannmitteln. Wenn Sie die Form Ihres Kopfes kennen, geben Sie in Ihrer eigenen Kopie der Maschinendatei einen Körper an, der den Kopf enthält, und entfernen Sie `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Bedeutung.** Der Envelope-Verifizierer hat gerade, aufrechte Schnittbewegungen mit flachem Schaftfräser oder Torusfräser gegen den Volumenkörper des Modells auf Konturverletzungen geprüft (Bogenbewegungen oder geschwenkte Bewegungen werden sicherheitshalber als Konturverletzungen gewertet), aber er hat das verbleibende Rohteilmaterial für diese Fräser nicht gemessen. Er misst es beim Schlichten mit 3D Finish Waterline bei der angegebenen Schnitttiefe (Stepdown); Sie sehen diese Warnung dort trotzdem, wenn das Modell mehr Flächen hat, als die Prüfung abtastet, oder eine nach unten zeigende Fläche innerhalb der Ebenen. MCP `verify` meldet dies als Art `rest_unjudged`.

**Abhilfe.** Weil nicht gemessenes verbleibendes Rohteilmaterial niemals als null behandelt wird, hält diese Warnung die Ausgabe durch den Postprozessor zurück. Verwenden Sie für Envelope-Arbeitsgänge zum Schlichten einen Kugelkopffräser, oder prüfen Sie den Modus des Arbeitsgangs und die Werkzeugart, bevor Sie den Postprozessor ausführen.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Bedeutung.** Ein Schlichten mit 3D Finish Waterline mit einem flachen Schaftfräser oder Torusfräser lässt Rohteilmaterial stehen, das der Fräser nicht erreichen kann: Würde er so positioniert, dass er das Modell dort berührt, würde er einen Schnitt in eine benachbarte Fläche machen. Die übliche Ursache ist eine Innenecke mit einem kleineren Radius als dem des Werkzeugs. Die Zahl ist das größte stehen gebliebene Rohteilmaterial, gemessen an den Schnitten dieses Arbeitsgangs. MCP `verify` meldet dies als Art `rest_unformed`.

**Abhilfe.** Die Warnung hält die Ausgabe durch den Postprozessor zurück, auch wenn ein späterer Arbeitsgang die Ecke bearbeiten würde. Verwenden Sie ein Werkzeug, dessen Radius nicht größer ist als der der Ecke.

## Maschinengrenzen

### `machine <name>: <n> limit problem(s): ...`

**Bedeutung.** Das Programm verlangt mehr, als die montierte Maschine laut ihren Angaben kann. Jedes Problem wird benannt. Zwei davon werden Sie häufig sehen:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (oder `below`): Die Spindeldrehzahl liegt außerhalb des Bereichs der Maschine.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: Eine Bewegung geht über das Ende einer Achse hinaus.

**Ursachen.** Das Programm liegt tatsächlich außerhalb des Bereichs der Maschine, oder die Zahl in der Maschinendatei ist falsch.

**Abhilfe.**
1. Bei rpm ändern Sie die Spindeldrehzahl des Arbeitsgangs (oder die des Werkzeugs).
2. Bei einem Verfahrweg verschieben Sie den Werkstücknullpunkt oder das Bauteil so, dass die Bewegung innerhalb des Verfahrwegs bleibt, oder wählen Sie eine andere Maschine.
3. Wenn die Zahl in der Maschinendatei falsch ist, korrigieren Sie sie im Maschineneditor anhand des Handbuchs der Maschine.

## Rohteil, Aufspannungen und Spannvorrichtungen

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Bedeutung.** Der Arbeitsgang benötigt ein Rohteil, gegen das er rechnen kann, und die Aufspannung hat keines.

**Abhilfe.** Gehen Sie zu Setup > Stock und definieren Sie das Rohteil (siehe [Aufspannungen](@/guide/set-up/setups.md)), dann generieren Sie erneut. Der Dialog des Maschinenschraubstocks sagt dasselbe mit anderen Worten: Ein Maschinenschraubstock spannt das Rohteil, nicht das importierte Modell.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Bedeutung.** Zwischen dem Maschinenschraubstock und dem Rohteil besteht eine Überlappung, daher kann der Maschinenschraubstock nicht platziert werden.

**Abhilfe.** Verschieben Sie den Maschinenschraubstock, bis er frei vom Rohteil ist (oder korrigieren Sie die Größe oder Position des Rohteils auf der Seite Stock), und platzieren Sie ihn erneut.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Bedeutung.** Ein Arbeitsgang 2D Pocket, 2D Adaptive oder 2D Offset mit dem Rohteil als Quelle, der um stehen bleibendes Werkstoffmaterial des Bauteils herum arbeitet, kann den Fräser nach Anwendung der Bereichseinstellungen und des Aufmaßes nirgends im Rohteilstreifen platzieren. Bei einem rechteckigen Band zwischen Rohteil und Bauteil enthält die Meldung `(minimum side width <w>)`; bei gekrümmten, konkaven oder Bändern mit mehreren Inseln fehlt diese Breite. Alle Längen sind in Dokumenteinheiten angegeben.

**Abhilfe.** Verwenden Sie ein kleineres Werkzeug, vergrößern Sie die Rohteilzugabe unter Setup > Stock, verringern Sie das Aufmaß, oder bearbeiten Sie stattdessen die Außenkontur des Bauteils mit einem Schnitt über **2D Contour**.

## Werkzeuge

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Bedeutung.** Ein Drehwerkzeug hat keine Orientierung der Wendeschneidplatte, daher kann CamCraft nicht feststellen, welche Ecke angekratzt wird.

**Abhilfe.** Öffnen Sie das Werkzeug im Werkzeugeditor und setzen Sie seine Orientierung als Drehwerkzeug (lathe orientation) auf die Zahl 1 bis 9, die zur Wendeschneidplatte passt.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Bedeutung.** Der Werkzeughalter, den Sie gezeichnet, importiert oder aus der Bibliothek gewählt haben, wurde nicht angenommen. Der Grund folgt. Bei einem Werkzeughalter aus der Bibliothek kann er `a Ø<d> mm shank does not fit - the holder takes <sizes>` oder `there is no holder '<name>' in the holder library` lauten; bei einem Werkzeugkörper `the tool body reaches into the flutes`.

**Abhilfe.** Wählen Sie einen Werkzeughalter, der den Schaft des Werkzeugs aufnimmt, oder korrigieren Sie das Profil so, dass es am Ende des Schafts beginnt, und wenden Sie es erneut an. Das Werkzeug behält seinen zylindrischen Werkzeughalter, bis ein Profil angenommen wird.

## Das Programm wird nicht geschrieben

### `cannot write <path>: <reason>`

**Bedeutung.** Das NC-Programm konnte nicht an dem von Ihnen gewählten Ort gespeichert werden. Es wurde nichts ausgegeben.

**Ursachen.** Der Ordner existiert nicht oder ist schreibgeschützt, die Datei ist in einem anderen Programm geöffnet, oder der Datenträger ist voll.

**Abhilfe.** Schließen Sie die Datei an der anderen Stelle, wählen Sie einen Ordner, in den Sie schreiben können, und führen Sie den Postprozessor erneut aus.

### `<operation>: no post resolved for its setup`

**Bedeutung.** Die Aufspannung des Arbeitsgangs hat keinen Postprozessor.

**Abhilfe.** Öffnen Sie die Seite Post der Aufspannung und wählen Sie einen integrierten Postprozessor, oder laden Sie ein `.cps`-Postprozessorskript mit **Load post (.cps)**.

## Ein Modell importieren

### `file is empty`

**Bedeutung.** Die von Ihnen gewählte Datei hat keinen Inhalt.

**Abhilfe.** Exportieren Sie das Modell erneut aus Ihrem CAD-Programm und importieren Sie die neue Datei.

### `corrupt STL: <reason>` (auch `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Bedeutung.** Die Datei konnte nicht in dem Format gelesen werden, das ihre Dateiendung angibt. Der Grund nach dem Doppelpunkt sagt, wo der Fehler aufgetreten ist. Es wurde nichts importiert.

**Ursachen.** Eine Datei, die durch einen fehlgeschlagenen Kopiervorgang oder Download abgeschnitten wurde; eine Datei, die auf eine andere Dateiendung umbenannt wurde; ein Export, der etwas anderes als ein Modell geschrieben hat.

**Abhilfe.** Exportieren Sie erneut aus dem CAD-Programm und prüfen Sie, ob sich die Datei dort öffnen lässt.

### `STEP model not meshed: <reason>`

**Bedeutung.** Die STEP-Datei wurde gelesen, aber CamCraft konnte von einem Körper kein Netz erzeugen, das innerhalb der Importtoleranz bleibt. Der Grund nennt den Körper und was die Vernetzung verhindert hat. Es wurde nichts importiert: Ein Netz, das außerhalb seiner Toleranz liegt, wird niemals für eine Werkzeugbahn verwendet.

**Ursachen.** Meist eine Grenze des Vernetzers, kein Fehler in der Datei. Zum Beispiel sagt `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm`, dass der Vernetzer die Verfeinerung der Fläche 0 beendet hat, während seine Dreiecke noch 0.27 mm von der Oberfläche abwichen, und der Import benötigt 0.005 mm. Andere Gründe nennen einen Körper, der für die Toleranz zu groß ist, oder ein Netz, das sich nicht schließt.

**Abhilfe.** Bei einer Fläche oder einer Kante, die `capped` war, exportieren Sie diese Fläche oder Kurve erneut in einer einfacheren Form (zum Beispiel als B-Spline vom Grad 3), oder importieren Sie eine STL des Bauteils. Bei den anderen Gründen exportieren Sie das Modell erneut, oder importieren Sie eine STL.

### STEP-Kurvenunterteilung abgelehnt

**Bedeutung.** Eine Kante oder eine Sweep-Kurve ist unstetig, erzeugt nicht endliche Punkte oder überschreitet das begrenzte Auswertungsbudget. Die Meldung nennt die Kante und die Schale oder die Sweep-Fläche. CamCraft bricht diesen Import ab, statt unbegrenzt Zeit für die Unterteilung aufzuwenden.

**Abhilfe.** Reparieren Sie die Quellgeometrie oder exportieren Sie sie erneut. Ein verbundener B-Spline-Knoten kann gültig sein; ein tatsächlicher Sprung kann nicht durch eine grobe Toleranz sicher gemacht werden.

Eine Schale, die dieselbe Fläche mehr als einmal aufführt, wird beim Lesen der Schale abgelehnt, noch bevor eine Fläche vernetzt wird. Die Meldung nennt die Fläche, zum Beispiel "face #53 is used twice" (Fläche wird zweimal verwendet). Korrigieren Sie das Ausgangsmodell; weiten Sie keine Toleranz auf, um daran vorbeizukommen.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Bedeutung.** Ein Hinweis, keine Ablehnung. Ein Flächenmodell (ein Flächenverbund, kein geschlossener Volumenkörper) hat zwei Flächen, deren offene Kanten nebeneinander verlaufen, aber nicht verbunden sind: ein Riss innerhalb des Flächenverbunds. Der Hinweis nennt jedes Flächenpaar einmal (die ersten acht, dann "and N more" (und N weitere)) und den größten Spalt. Der Flächenverbund wird wie bisher importiert. Ein sehr großer Flächenverbund erhält stattdessen "the free edges of the sheet were not checked for gaps between its faces" (die freien Kanten wurden nicht auf Spalte zwischen den Flächen geprüft).

**Abhilfe.** Wenn der Riss für die Werkzeugbahn von Bedeutung ist, vernähen Sie diese Flächen im CAD-Programm und importieren Sie die Datei erneut.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Bedeutung.** Ein Volumenkörper konnte nicht geschlossen vernetzt werden, und CamCraft konnte die Flächen, die offen bleiben, nicht benennen. CamCraft lehnt den Import ab, statt ein Modell mit einem Loch zu liefern, auf das keine Meldung hinweist.

**Abhilfe.** Reparieren Sie den Volumenkörper im CAD-Programm oder exportieren Sie ihn dort erneut.

### STEP-Import wegen eines Eckpunkts abseits seiner Kanten abgelehnt

**Bedeutung.** Nach der automatischen Reparatur hat der Volumenkörper noch eine Lücke an einem Endpunkt, die größer als die Importgrenze ist. Die Grenze ist 0.001 mm, wenn die Datei keine Toleranz angibt; eine Datei, die eine angibt, erhält diese Toleranz, innerhalb von 0.001 bis 0.01 mm. Die Ablehnung nennt die verwendete Grenze und gibt die Lücke sowie die Koordinaten des Eckpunkts mit der größten Lücke in Millimetern an, zum Beispiel `vertex (40.000000, 40.000000, 60.500000) mm`, sodass Sie ihn im CAD-Programm finden können.

**Abhilfe.** Reparieren Sie das Modell an diesem Eckpunkt oder exportieren Sie es erneut.

Manche Dateien werden mit weniger Problemen gelesen als früher. Ein Volumenkörper wird nicht mehr abgelehnt, wenn der Kernel eine erzeugte Kurve auf einer Fläche um einen Rundungsfehler vor deren Kante enden lässt (eine Fusion-Ellipsenkante an einem Eckenradius). Eine Datei, deren gekrümmte Kanten abseits ihrer Flächen liegen und die eine Toleranz angibt, kann noch einmal mit einer gröberen Toleranz als der angeforderten vernetzt werden, soweit es ihre Kantenlücken zulassen. Dieses Modell hat eine verringerte Genauigkeit, und die Prüfungen behandeln es entsprechend; eine Datei, die sich auch dann nicht vernetzen lässt, wird abgelehnt, und die Meldung nennt die angeforderte Toleranz. Der Abbruch eines STEP-Lesevorgangs greift jetzt auch während der Kurvenerzeugung einer Fläche mit vielen Kanten.

### Modell '<model>' wurde `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Bedeutung.** Das Modell wurde zur Ansicht geladen, aber bei einer geschlossenen STEP-Schale fehlen nach dem Vernetzen Wände. Die Modellseite und der Importstatus benennen das Loch. Jeder Arbeitsgang an dem Modell wird beim Postprozessor abgelehnt, weil keiner Prüfung auf Konturverletzungen gegen dieses Modell vertraut werden kann.

**Abhilfe.** Exportieren Sie das Modell erneut oder importieren Sie eine einwandfreie STL-Datei. Ein höheres Facettenbudget hilft gegen grobe Oberflächen, nicht gegen diese fehlenden Wände. Beim Import von Werkzeugkörpern und Spannvorrichtungen werden solche Schalen weiterhin abgelehnt, statt unvollständig geladen zu werden.

### `unsupported file type: <ext>`

**Bedeutung.** CamCraft liest STEP-, STL- und OBJ-Dateien; diese Dateiendung gehört zu keinem dieser Formate.

**Abhilfe.** Exportieren Sie das Modell als STEP (am besten, da exakte Flächen erhalten bleiben), STL oder OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Bedeutung.** IGES-Dateien (`.iges`, `.igs`) und native CAD-Dateien (zum Beispiel `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) werden ausdrücklich unter Nennung des Formats abgelehnt: CamCraft hat dafür keinen Reader. Die Desktop-App hat in **Settings > Tools and import** eine Zeile **cadmpeg program** für einen Konverter von nativen Dateien nach STEP, aber noch wird kein natives Format damit konvertiert. In der Browserversion werden dieselben Dateien abgelehnt, bevor der Import beginnt.

**Abhilfe.** Exportieren Sie das Modell aus Ihrem CAD-Programm erneut als STEP.

### `model exceeds the import limit`

**Bedeutung.** Das Modell hat mehr Facetten, als ein Import enthalten darf.

**Abhilfe.** Exportieren Sie ein gröberes Netz oder eine STEP-Datei (sie wird beim Import im Rahmen eines Budgets tesselliert).

### `imported mesh contains non-finite coordinates`

**Bedeutung.** Die Datei enthält eine Koordinate, die keine Zahl ist, daher kann dem Modell nicht vertraut werden.

**Abhilfe.** Reparieren Sie das Modell im CAD-Programm oder exportieren Sie es dort erneut.

### `the STEP file states no length unit`

**Bedeutung.** Die STEP-Datei hat in ihren Einheitenkontexten keine Längeneinheit. CamCraft liest das Modell nicht in einer geratenen Einheit, weil eine falsche Annahme das Bauteil 25.4-mal zu groß oder zu klein macht.

**Abhilfe.** Wählen Sie in der Desktop-App die Einheit in der Abfrage **Length unit**, die beim Import erscheint. Ein Skript oder ein MCP-Client importiert die Datei erneut, wobei `units` auf `"mm"` oder `"in"` gesetzt ist. Bei einer Werkzeugaufnahme oder einer Spannvorrichtung exportieren Sie die Datei erneut mit angegebener Einheit. CamCraft speichert die Antwort nicht: Beim nächsten Import der Datei, auch beim Import nach einer Änderung an einer verknüpften Datei, wird erneut gefragt.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Bedeutung.** Eine STEP-Datei deklariert mehr als eine Längeneinheit, und diese widersprechen sich. CamCraft lehnt die Datei ab, statt den Maßstab Ihres Bauteils zu raten.

**Abhilfe.** Exportieren Sie die STEP-Datei erneut mit nur einer Längeneinheit. Eine Datei in Zoll, die 25.4-mal zu klein oder zu groß ankommt, wurde ohne Angabe der Einheit exportiert: Prüfen Sie die Größe auf der Modellseite und exportieren Sie erneut in Millimetern.

### Ein Bearbeitungsnetz wird abgelehnt oder erneut berechnet

Ein Bearbeitungsnetz ist die Oberfläche, die die Prüfungen auf Konturverletzungen auslesen. Überschreitet seine gemessene Abweichung vom Modell die angeforderte Toleranz, versucht CamCraft es einmal erneut mit der halben Sehne, wobei alle Abnahmeprüfungen beibehalten werden, und vermerkt die feinere Sehne im Netzbericht. Die Abweichung an Spline- und Rotationsflächen wird durch orthogonale Projektion gemessen, und die Fehlerschranke deckt auch die Fläche zwischen den Stichprobenpunkten ab, nicht nur die Stichprobenpunkte selbst. Ein Netz, dessen Fehlerschranke die Toleranz weiterhin überschreitet, wird abgelehnt, und die Meldung nennt es. Exportieren Sie ein Modell mit einfacheren Flächen erneut, oder akzeptieren Sie eine gröbere Toleranz nur dann, wenn das Bauteil es zulässt.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Bedeutung.** Das STEP-Modell wurde gröber tesselliert als mit der üblichen Obergrenze, um innerhalb des Facettenbudgets zu bleiben, und die Modellseite weist darauf hin.

**Abhilfe.** Wenn Sie engere Prüfungen benötigen, erhöhen Sie das **STEP facet budget** auf der Modellseite und importieren Sie erneut. Wenn eine Fläche die Obergrenze der Auswertungen bei der Verfeinerung erreicht hat oder eine gekrümmte Fläche nicht gemessen werden konnte, hilft ein größeres Budget nicht: Exportieren Sie das Modell erneut oder importieren Sie eine STL-Datei.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Bedeutung.** Die Sicherheitsprüfungen des Arbeitsgangs benötigen ein feineres Modell als das importierte, daher wird die Ausgabe durch den Postprozessor blockiert, statt ungeprüft durchgelassen zu werden. Eine verwandte Form endet auf `imported too coarsely to verify; re-import with a larger STEP facet budget`. Zwei weitere Formen nennen ihre Ursache: `imported too coarsely to verify because a face hit the refinement evaluation cap` und `imported too coarsely to verify because a curved face could not be measured`. Die Ursache bleibt über Bearbeitungen, Rückgängig und die Projektdatei hinweg beim Modell gespeichert.

**Abhilfe.** Tun Sie, was die Meldung sagt. Bei der allgemeinen Form importieren Sie das Modell erneut mit einem größeren **STEP facet budget** und generieren dann neu. Bei der Obergrenze der Auswertungen oder einer nicht gemessenen gekrümmten Fläche hilft ein größeres Budget nicht: Exportieren Sie das Modell erneut aus Ihrem CAD-Programm oder importieren Sie eine STL-Datei und generieren Sie dann neu.

## Drehen

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Bedeutung.** Einem Arbeitsgang zum Drehen wurde ein Werkzeug zugewiesen, das keine Wendeschneidplatte zum Drehen ist. Derselbe Wortlaut beginnt auch für Profile Rough (Kontur-Schruppen), Profile Finish (Kontur-Schlichten), Chamfering, Taper Turning (Kegeldrehen) und Multi-Pass Turning.

**Abhilfe.** Wählen Sie auf der Registerkarte Geometry des Arbeitsgangs eine Wendeschneidplatte zum Drehen.

### `the part's axis of revolution is not the lathe spindle: ...`

**Bedeutung.** Das Bauteil steht schräg oder liegt neben der Mittellinie der Hauptspindel, sodass beim Drehen mit dem ausgegebenen Programm ein Kegel oder ein Exzenter entstehen würde. Die Meldung gibt die Neigung und den Versatz an.

**Abhilfe.** Richten Sie die Achse des Bauteils an der Z-Achse des Weltkoordinatensystems aus und verschieben Sie den Werkstücknullpunkt auf die Hauptspindel, wie die Meldung sagt, und generieren Sie dann neu.

### `a Plasma Profile operation cannot be posted through a lathe post` (auch für Probe)

**Bedeutung.** Ein Postprozessor für Drehmaschinen lässt das Werkstück mit der Drehzahl des Werkzeugs rotieren; ein Arbeitsgang, der keine Drehbearbeitung ist, würde falsch ausgegeben. Eine Meldung, die mit `a <kind> operation would be posted on the work spindle` beginnt, ist dieselbe Ablehnung für einen Arbeitsgang zum Fräsen.

**Abhilfe.** Geben Sie den Arbeitsgang über den Postprozessor für seine eigene Maschine aus, bearbeiten Sie ihn als C-Achsen-Bearbeitung mit angetriebenen Werkzeugen, sofern die Maschine das bietet, oder unterdrücken Sie den Arbeitsgang.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Bedeutung.** Das Werkzeug des Arbeitsgangs ist kein Brenner.

**Abhilfe.** Wählen Sie als Werkzeug einen Brenner; sein Durchmesser ist die Schnittfugenbreite.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Bedeutung.** Ein Plasma-Arbeitsgang hat keine Werkzeugbahn, daher hatten die Prüfungen der Schnittreihenfolge und der Schnittfuge nichts zu bewerten.

**Abhilfe.** Wählen Sie den Arbeitsgang aus, klicken Sie auf **Generate** und geben Sie ihn dann erneut über den Postprozessor aus.

### `the 3D stock sim does not run for plasma`

**Bedeutung.** Kein Fehler: Der Bericht besagt, dass ein Brenner nach den Plasma-Regeln bewertet wird (Reihenfolge der Schnitte, Kreuzen der Schnittfuge und dergleichen) und nicht durch die 3D-Rohteilsimulation.

**Abhilfe.** Keine; wenn die Plasma-Regeln das Programm ablehnen, benennt der Postprozessor das Problem.

## Ein Problem melden oder ein Feature anfragen

Öffnen Sie **Report an issue** in der Statusleiste neben **Debug info**. Geben Sie einen kurzen Titel ein und wählen Sie dann **Report a bug** oder **Request a feature**. CamCraft öffnet in Ihrem Browser ein vorausgefülltes GitHub-Issue. Der Titel, die Diagnoseinformationen und das Label für Fehler oder Verbesserung sind bereits eingetragen. Ergänzen Sie, was passiert ist und mit welchen Schritten es sich reproduzieren lässt, und senden Sie das Issue dann in GitHub ab. Das Öffnen des Browsers sendet es nicht für Sie ab.

Dieselbe Schaltfläche fordert einen Screenshot des gesamten Anwendungsfensters an und kopiert ihn in die Zwischenablage. Fügen Sie das Bild in die Beschreibung des GitHub-Issues ein. Die Statuszeile bestätigt das Kopieren oder meldet, dass kein Screenshot angekommen ist. Prüfen Sie zuerst die offenen Issues, um ein Duplikat zu vermeiden. Kann CamCraft das Fensterbild nicht zurücklesen, meldet die Statuszeile dies und bleibt nicht beim Kopieren stehen. Der vollständige Textbericht bleibt erhalten.

## Verbindungseinstellungen für AI Chat

Öffnen Sie **AI Chat** über **View > Panels**. Wählen Sie einen **Provider** und ein **Model**. Desktop-Versionen unterstützen Anthropic, OpenAI (ChatGPT-Modelle), Gemini und Ollama. Alle lokalen Voreinstellungen des Panels verwenden Ollama. Das Panel hat kein Feld für den Endpunkt. Für andere Laufzeitumgebungen und externe Agenten siehe die [KI-Anleitung](../../automate/ai/). Cloud-Schlüssel kommen zuerst aus `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` oder `GEMINI_API_KEY`, dann aus dem Schlüsselbund des Betriebssystems. Verwenden Sie **Set API key...** im Panel, um einen Schlüssel im Schlüsselbund des Betriebssystems zu speichern; Schlüssel werden weder im Projekt noch in den Einstellungen gespeichert.

**Offline only** (unter **Settings > AI**) bleibt zwischen den Programmläufen gespeichert und erlaubt nur Loopback-Endpunkte auf diesem Computer. Schalten Sie die Option aus, um einen Cloud-Provider zu verwenden. Ein nicht lokaler Endpunkt mit unverschlüsseltem HTTP wird abgelehnt. Dies ist nur ein kurzer Hinweis zur Verbindung; die vollständigen Schritte zur Einrichtung finden Sie in der [KI-Anleitung](../../automate/ai/).

## Noch nicht behandelt

Die Ablehnungen bei Draht- und Senkerosion stehen noch nicht auf dieser Seite. Wenn Sie auf eine Meldung stoßen, die hier nicht aufgeführt ist, [melden Sie sie](https://github.com/NeoTech/Camcraft/issues) mit dem Meldungstext und, wenn möglich, mit der Projektdatei.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
