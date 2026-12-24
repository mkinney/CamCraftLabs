> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Den Postprozessor für die Brother HS-70A testen

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Der Postprozessor `brother-hs-wire.cps` ("Brother HS Wire EDM") und die Maschinendatei `brother-hs70a.mch` ("Brother HS-70A") sind nach Brother-Handbüchern geschrieben, nicht an einer laufenden CNC-Steuerung (#7518). Bisher hat niemand ihre Ausgabe an einer HS-70A ausgeführt. Diese Seite sagt dem ersten Tester, wie er das Programm sicher Schritt für Schritt prüft und was er melden soll.

Die Quellen und die Seite jeder Tatsache stehen in `docs/decisions/7518-brother-hs-wire-post.md`.

## Was der Postprozessor schreibt

Ein quadratischer Stempel von 20 x 20 mm, mit den Standardoptionen ausgegeben, ergibt dieses Programm (die Golden-Referenzdatei `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

Der Versatz von 0.165 mm ist die Beispielbedingung (Drahtelektrode 0.25 mm, Spalt 0.04 mm).

- `G92 X Y` sagt: „die Drahtelektrode steht jetzt auf diesem Punkt“. Sie bringen die Drahtelektrode vor dem Zyklusstart dorthin (Tippbetrieb, Kantensuche oder Lochzentrierung, Drahtelektrode senkrecht), wie es das Bedienhandbuch der HS-70A für den Startpunkt der Bearbeitung beschreibt.
- Das Programm hält an (`M00`), damit Sie die Drahtelektrode einfädeln und die Bedingung laden können, und nochmals, damit Sie die Drahtelektrode abschneiden und den Butzen entfernen können.
- Kein `F`-Wort: Die Bedingung legt die Schnittgeschwindigkeit fest.
- Kein `G41` / `G42`: Der Drahtversatz (Drahtradius plus Arbeitsspalt) ist bereits in der Werkzeugbahn enthalten. Setzen Sie den Versatz der CNC-Steuerung auf null, oder rufen Sie kein Korrekturregister auf.
- Bögen sind `G2` / `G3` mit `I J`, gemessen vom Bogenanfang.

## Vor dem ersten Test

1. Öffnen Sie den Maschineneditor für "Brother HS-70A". Geben Sie die Verfahrwege X, Y, U und V Ihrer Maschine ein. Die Handbücher nennen sie nicht, daher enthält die Datei keine.
2. Ersetzen Sie die Beispielbedingungen `1` und `2`: Setzen Sie den Drahtdurchmesser und den Arbeitsspalt der Bedingung, die Sie an der CNC-Steuerung laden werden. Der Versatz der Werkzeugbahn ist der halbe Drahtdurchmesser plus der Spalt. Mit den Beispielzahlen ist die Bauteilgröße falsch.
3. Geben Sie einen quadratischen Stempel von 20 x 20 mm (Wire Contour, Seite Punch, Startpunkt 10 mm außerhalb des Quadrats) mit dem Postprozessor für eine flache Abfallplatte von etwa 10 mm Dicke aus.

## Schritt 1 - Programm am Bildschirm der CNC-Steuerung prüfen (ohne Bewegung)

1. Laden Sie die Datei in die CNC-Steuerung (wie das geht, steht in den Fragen unten). Der Datenschutzschlüssel muss auf OFF stehen, um ein Programm zu laden oder zu bearbeiten.
2. Lesen Sie das Programm auf dem Bildschirm PROGRAM durch. Achten Sie auf Alarme, wenn die CNC-Steuerung es liest. Notieren Sie Alarmnummer und Text jedes Alarms.
3. Schalten Sie die Maschinensperre ein ([M.LCK]) und führen Sie das Programm im Modus MEM aus. Die Achsen bewegen sich nicht. Prüfen Sie auf dem Grafik- oder Positionsbildschirm, dass:
   - die Werkzeugbahn ein Quadrat von 20 x 20 ist, nicht 20 x 20 µm und nicht 1000-mal zu groß (Frage des Dezimalpunkts);
   - der Startpunkt dort liegt, wo der Programmkommentar es sagt;
   - das Programm bei jedem `M00` anhält;
   - der Lauf bei `M02` ohne Alarm endet.
4. Schalten Sie die Maschinensperre aus.

## Schritt 2 - Trockenlauf ohne eingefädelte Drahtelektrode

1. Fahren Sie Z hoch, sodass die obere Düse weit von der Platte entfernt ist.
2. Fädeln Sie die Drahtelektrode nicht ein. Lassen Sie die Bearbeitungsleistung ([ELEC]) und das Wasser ausgeschaltet.
3. Setzen Sie die Drahtführungen auf den Startpunkt.
4. Führen Sie das Programm im Modus MEM mit langsamem Vorschub aus (Trockenlaufmodus oder niedrigste Maschinentisch-Geschwindigkeit). Drücken Sie bei jedem `M00` erneut [START].
5. Beobachten Sie, wie die Drahtführungen dem Quadrat folgen. Halten Sie mit [HOLD] an, wenn eine Düse einer Spannpratze nahe kommt.

## Schritt 3 - das Quadrat in Abfallmaterial schneiden

1. Verwenden Sie eine sanfte Bedingung aus Ihrer eigenen Bedingungstabelle (geringe Leistung).
2. Fädeln Sie die Drahtelektrode am Startpunkt ein, Drahtelektrode senkrecht.
3. Führen Sie das Programm aus. Laden Sie beim ersten `M00` die Bedingung und drücken Sie dann [START].
4. Schneiden Sie nach dem Schnitt beim zweiten `M00` die Drahtelektrode ab und entfernen Sie den Butzen.
5. Messen Sie das Quadrat. Melden Sie das gemessene Maß und die verwendete Drahtelektrode, den Spalt und den Versatz.

## Postprozessor-Optionen zum Ausprobieren, wenn die CNC-Steuerung ein Wort ablehnt

| Option | Standard | Versuchen Sie das, wenn |
|---|---|---|
| Number format (Zahlenformat) | Dezimalpunkt (`X12.5`) | Das Quadrat ist 1000-mal zu klein oder die CNC-Steuerung lehnt den Punkt ab: Wählen Sie Integer um (`X12500`) |
| Startpunkt | `G92 X Y` | Die CNC-Steuerung lehnt `G92` ab: Wählen Sie Work offset, setzen Sie den Werkstücknullpunkt an der CNC-Steuerung |
| Write G21 / G20 (schreiben) | ein | Die CNC-Steuerung lehnt `G21` ab |
| Write the O line (O-Zeile schreiben) | ein | Die CNC-Steuerung lehnt die `O`-Zeile in einer Datei ab |
| Condition call (Bedingungsaufruf) | `M00`-Halt und ein Hinweis | Sie bestätigen, dass `G210 U<n>` eine gespeicherte Bedingung aufruft |
| Line ending (Zeilenende) | LF | Die Übertragung benötigt CR LF |

## Offene Fragen

Bitte beantworten Sie jede Frage im Issue oder im PR, mit dem Alarmtext, falls es einen gibt.

1. Liest die HS-70A einen Dezimalpunkt (`X12.5`) oder ganzzahlige µm (`X12500`)?
2. Akzeptiert sie `G21` und `G20`?
3. Akzeptiert sie `G92 X Y`? Wenn nicht, welcher Code setzt den Startpunkt?
4. Akzeptiert sie `%` und eine `O`-Zeile in einer Datei?
5. Welcher Code ruft eine gespeicherte Bedingung auf (`G210 U<n>`)? Oder stellen Sie Bedingungen nur am Bildschirm ein?
6. Mit AWT: Welcher M-Code fädelt die Drahtelektrode ein (M522?) und welcher M-Code schneidet sie ab?
7. Welcher Code schaltet das Konischschneiden ein, und welches Wort gibt den Winkel an? (Der Postprozessor lehnt das Konischschneiden ab, bis dies bekannt ist.)
8. Verwendet Ihre Werkstatt `G41` / `G42 H<n>` (den Drahtversatz der CNC-Steuerung)?
9. Akzeptiert die CNC-Steuerung `M01`? (Der Postprozessor schreibt für jeden Halt `M00`.)
10. Wie gelangen Programme zur CNC-Steuerung (Ethernet, RS-232C, Diskette, USB)? Welches Zeilenende, welche Baudrate und welche Parität?
11. Wie groß sind die Verfahrwege in X, Y, U, V und Z, und wie groß ist der maximale Winkel beim Konischschneiden?
12. Ist die Funktion für Fase/Rundung an Ecken standardmäßig eingeschaltet?

Wenn der Test abgeschlossen ist, melden Sie ihn mit dem Issue-Formular "Machine support report".

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28de%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28de%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
