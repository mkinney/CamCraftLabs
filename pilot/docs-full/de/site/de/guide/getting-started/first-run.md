+++
title = "Erster Start"
description = "Das Fenster, das Menüband und eine erste Werkzeugbahn."
weight = 2
aliases = ["guide/first-run/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

## Zuerst im Browser ausprobieren

Wenn das Release dieser Website eine Browser-Version hat, öffnet [CamCraft im Browser](@/app.md) diese, ohne dass etwas installiert werden muss (sie benötigt einen Browser mit WebGL2: einen aktuellen Chrome, Firefox, Edge oder Safari), sodass Sie sich im unten beschriebenen Fenster umsehen können; wenn es keine gibt, steht das auf jener Seite, und die Startseite sagt, was zutrifft. Die Browser-Version öffnet ein Modell oder ein Projekt mit der Dateiauswahl des Browsers. Save und Save As laden das Projekt herunter. Post lädt das Programm herunter, wenn Output auf ein kombiniertes Programm eingestellt ist; eine Datei je Arbeitsgang wird abgelehnt. Der Aufspannplan, die Werkzeugliste, die STL des bearbeiteten Rohteils und der Export der Werkzeugbibliothek werden ebenfalls als Dateien heruntergeladen. Dateibefehle, die einen Ordner oder eine Auswahl benötigen, über die der Browser noch nicht verfügt (zuletzt verwendete Dateien, Themendateien, Spannvorrichtungsdateien und die Spannvorrichtungsbibliothek sowie einige Exporte wie die Agie-Prüfdatei, Profil-DXF und Werkzeughalter-Dateien), sind ausgegraut oder werden mit Angabe des Grundes in der Statuszeile abgelehnt. Für die eigentliche Arbeit installieren Sie eine [Desktop-Version](@/guide/getting-started/install.md).

## Das Fenster

Die Tastenkürzel auf dieser Seite sind mit Ctrl angegeben. Drücken Sie unter macOS stattdessen Cmd (Cmd+N, Cmd+O und so weiter): CamCraft belegt sie dort mit der Befehlstaste.

- **Die Anwendungsleiste** ist der dunkle Streifen ganz oben. Links enthält sie den Namen CamCraft und die Menüs **File**, **Edit**, **View**, **Operations**, **Window** und **Help**; danach folgen die Schnellaktionen **Save**, **Undo** und **Redo**, die Schaltfläche **Home** (die Startseite, siehe unten) und eine Registerkarte für das geöffnete Dokument mit einer Schaltfläche zum Schließen. Rechts befinden sich **Donate**, **Feedback**, **Help** und **Settings**. Jedes Menü wird aus derselben Befehlstabelle wie das Menüband aufgebaut, daher steht ein Befehl nur in einem Menü, und eine Zeile, die einen Dialog öffnet, endet mit "…". **File** listet außerdem die zuletzt verwendeten Projekte (**Open recent**) und Modelle (**Import recent**) auf. **Operations** listet Setup, Stock und Origin, je ein Untermenü für jeden Arbeitsgangbereich, Generate sowie Simulate, Paths und Deviate auf. **View** hat das Untermenü **Panels** (Browser-, Eigenschaften- und AI-Chat-Bereiche ein- oder ausblenden, das Menüband einklappen, Bereichsanordnungen, Layout zurücksetzen) und das Untermenü **Theme** (die Themes, **Browse…** und die Modi für Farbsehschwächen). Wenn das Fenster zu schmal ist, wandern die Menüs, die nicht hineinpassen, hinter ein Menü **More**.
- **Das Menüband** ist eine Karte unter der Anwendungsleiste: eine Zeile von Schaltflächen mit ihren Namen. Es hat keine Registerkarten. Die Maschine der aktiven Aufspannung bestimmt, was darin steht, daher bleibt es gleich, während Sie Arbeitsgänge auswählen.
  - **Setup** enthält {{ <icon name="tree-setup" /> }} **Setup** (die Seite der aktiven Aufspannung) und {{ <icon name="tools" /> }} **Tools** (die Werkzeugbibliothek).
  - **Als Nächstes folgen die Arbeitsganggruppen.** Eine Fräsmaschine hat 2D, Drill (Bohren), 3D und Probe (Messtaster) sowie Multi-axis (Mehrachsbearbeitung), wenn die Maschinendatei eine Rundachse hat. Eine Drehmaschine hat Turning (Drehen) und Drill (Bohren). Eine Maschine zum Drahterodieren hat Wire EDM. Ein Klick auf eine Schaltfläche legt den Arbeitsgang an. Ein Dokument ohne Maschine zeigt die Gruppen einer 3-Achs-Fräsmaschine.
  - Die Arten, die Sie am häufigsten verwenden, stehen zuerst. Ein breites Fenster zeigt mehr davon. Die übrigen stehen unter **More** ihrer eigenen Gruppe. Ein ausgegrauter Arbeitsgang nennt den Grund in seinem Tooltip. Klicken Sie mit der rechten Maustaste auf einen Arbeitsgang, um ihn anzuheften: Er steht dann zuerst in seiner Gruppe (bis zu vier angeheftete).
  - **Run** steht immer rechts: {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G), {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) und {{ <icon name="act-post" /> }} **Post** (Ctrl+P). Die untere Hälfte von **Generate** öffnet ein Menü mit **Regenerate stale** und **Regenerate all**.
  - Klicken Sie auf den Namen einer Gruppe, um ein Menü mit allen ihren Befehlen zu öffnen. Setup hat dann auch **Stock** und **Origin** (den Werkstückversatz), und Run hat **Deviate**.
  - Ein Dokument mit mehr als einer Aufspannung zeigt die aktive Aufspannung und ihren Maschinentyp als Namen der Gruppe Setup, zum Beispiel "Setup2 · Wire EDM" (Drahterosion). Das Menü dieser Gruppe macht eine andere Aufspannung aktiv.
  - In einem schmalen Fenster wandern die letzten Gruppen in das Menü **»** am Ende der Zeile; kein Befehl wird weggelassen.
  - **View > Panels > Ribbon** klappt das Menüband auf die Namen seiner Gruppen ein, sodass die Ansicht den Platz gewinnt. Jeder Name öffnet weiterhin sein Menü. **Open ribbon** holt die Schaltflächen zurück. CamCraft behält die Wahl für den nächsten Start bei.
  - **Show machine type on the ribbon** (Settings > Appearance) fügt links in der Zeile eine Schaltfläche hinzu. Sie nennt den Maschinentyp der aktiven Aufspannung, und ihre Liste ändert die Maschine dieser Aufspannung.
- **Search commands** ist das Feld rechts in der Anwendungsleiste. Drücken Sie **S** (wenn kein Textfeld die Tastatureingabe hat) oder klicken Sie darauf, geben Sie einen Teil eines Namens, einer Gruppe oder eines Menüpfads ein und drücken Sie Enter oder klicken Sie auf eine Zeile, um den Befehl auszuführen. Ein Befehl, der gerade nicht ausgeführt werden kann, wird ausgegraut aufgelistet.
- **Der Browser** listet das Dokument auf: {{ <icon name="tree-part" /> }} Modelle, {{ <icon name="tree-setup" /> }} Aufspannungen mit ihrem {{ <icon name="tree-stock" /> }} Rohteil, {{ <icon name="tree-machine" /> }} Maschine, {{ <icon name="act-post" /> }} Postprozessor, {{ <icon name="tree-fixture" /> }} Spannvorrichtungen und {{ <icon name="tools" /> }} Werkzeuge sowie die {{ <icon name="tree-op-group" /> }} Arbeitsgänge.
  - Jede Arbeitsgangzeile hat ein Statuswort: **current**, **never** (noch nicht generiert), **stale**, **review**, **refused** (der Postprozessor lehnt ihn ab) oder **blocked**. Eine unauffällige Zeile oder eine Zeile mit Warnung zeigt ihr Wort am Zeilenende; eine Zeile mit stale oder review oder eine mit Warnungen trägt außerdem ein Warnzeichen. Eine Zeile mit refused oder blocked oder eine, deren Generierung fehlgeschlagen ist, trägt anstelle des Worts ein Fehlerzeichen und eine Schaltfläche "Show ... in Issues" (mit dem Namen des Arbeitsgangs). Die Schaltfläche öffnet die Karte Issues an der zugehörigen Zeile, wo der Grund genannt wird. Der Hover-Text beginnt mit dem Statuswort und der Art des Arbeitsgangs und enthält die Warnungen der Zeile.
  - Zeilen lassen sich mit ihren Pfeilen einklappen, und das Auge in einer Zeile blendet sie aus oder ein. Das Optionsfeld in einer Aufspannungszeile macht diese zur aktiven Aufspannung. Ziehen Sie einen Arbeitsgang, um die Reihenfolge im Programm zu ändern: Ablegen auf den oberen 30 Prozent einer Zeile setzt ihn vor diese Zeile, Ablegen auf dem übrigen Teil setzt ihn dahinter.
  - Die Tastatur funktioniert im Baum: Die Pfeiltasten wandern durch die Zeilen, Left und Right klappen ein und aus, Enter öffnet eine Zeile wie ein Klick, und F2 benennt eine Modellgruppe um.
  - Die Werkzeuge des Dokuments gehören zum Fenster **Tool library** – erreichbar über die Zelle Tools im Menüband oder über das Menü View dieses Browsers: Es listet jedes Werkzeug auf und öffnet, bearbeitet und löscht eines. Unter einer Aufspannung listet **Tools in this setup** die Werkzeuge auf, die die Arbeitsgänge der Aufspannung verwenden, mit ihren Werkzeugnummern.
  - Die Zeile Machine zeigt **not set** mit einem Warnzeichen, wenn die Aufspannung keine Maschine hat; ein Klick öffnet die Maschinenseite.
  - Solange das Programm keinen Arbeitsgang hat, steht am Fuß des Browsers der Hinweis "Setup first: machine, stock and work zero, then the operations in program order." (Zuerst die Aufspannung: Maschine, Rohteil und Werkstücknullpunkt, dann die Arbeitsgänge in der Reihenfolge des Programms.)
  - Derselbe Status, die Anzahl der Warnungen und die Anzahl der Ablehnungen durch den Postprozessor erscheinen im Band Properties, in den Pills, in der Browserzeile und in der Statuszeile. Ein Arbeitsgang, den der Postprozessor ablehnt, zeigt nie "OK" oder "up to date".
- **Der Eigenschaftenbereich** zeigt die Seite dessen, was Sie ausgewählt haben. Bei einem Werkzeug zeigt er die Einstellungen dieses Werkzeugs; das Durchsuchen der Werkzeugbibliothek erfolgt im separaten Fenster **Tool library** (siehe [Werkzeuge](@/guide/set-up/tools.md)).
- **Das Ansichtsfenster** zeigt Modell, Rohteil, Werkzeugbahnen und Simulation. Es ist der Platz, den die Karten des Browsers und der Eigenschaften frei lassen, und es wird unter ihnen gezeichnet. Es hat keine Registerkartenleiste.
- **Meldungen** erscheinen als kleine Hinweise unten rechts im Ansichtsfenster. Eine gewöhnliche Meldung verschwindet nach einigen Sekunden; eine Ablehnung oder eine Warnung bleibt, bis Sie sie schließen. Eine Ablehnung durch den Postprozessor und ein fehlgeschlagener Import bleiben außerdem in der Karte **Issues**.
- **Die Statusleiste** unten zeigt rechts drei Chips: die **Einheiten**, den **Werkstücknullpunkt**, den der Postprozessor der Aufspannung verwendet (zum Beispiel G54 oder `preset 1` bei einem Heidenhain-Postprozessor), und den **Postprozessor**. Fahren Sie mit der Maus über einen Chip, um zu lesen, was er ist. Die Leiste zeigt keine Anzahl der Arbeitsgänge. **Regenerate all stale** läuft im Hintergrund mit einer Fortschrittskarte und **Cancel**, und das Fenster bleibt bedienbar.

### Karten, Einklappen und Pills

Der Browser, der Eigenschaftenbereich und die anderen Bereiche sind Karten mit abgerundeten Ecken, einem kleinen Abstand dazwischen und einem weichen Schatten. Der Arbeitsbereich läuft auf dem Panel-Host von SolidCraft: Sie können eine Karte öffnen, schließen, einklappen, in der Größe ändern, stapeln und frei schweben lassen und das Layout als Panel-Setup speichern (**View > Panels**). Von einem älteren Build gespeicherte Panel-Setups werden beim Laden konvertiert. Ein Setup, das nicht konvertiert werden kann, wird unter Nennung seines Namens abgelehnt, und das Standardlayout bleibt bestehen; das Laden überschreibt nie die gespeicherte Datei, sodass ein älterer Build sie weiterhin lesen kann.

Wenn Sie eine seitliche Karte einklappen, bleibt sie als Kopfleiste an ihrem Platz: der Griff, der Titel mit seinem Status als Text und ein Pfeil zum Aufklappen, oben in ihrer Spalte und in der Breite der geöffneten Karte. Der übrige Teil der Spalte geht an die Ansicht. Ein Klick auf den Pfeil öffnet die Karte wieder an derselben Stelle und in derselben Größe. Ein Klick oder ein Ziehen auf einer eingeklappten Leiste löst in der Ansicht weder eine Auswahl noch ein Drehen aus. Das Einklappen ist ein Zustand der Ansicht: Es ist kein Befehl und fügt Undo nichts hinzu.

### Im Ansichtsfenster

- **Die Display-Pill** unten in der Mitte ist die Werkzeugleiste des Ansichtsfensters. Sie enthält **Display** und standardmäßig die Bedienelemente der Ansicht: die Ansichten von vorn, von oben, von rechts und isometrisch, Drehen, Verschieben, Zoomen und Alles einpassen. Werkzeugbahnen und der Drahtmodell-Schalter sind nicht in der Standardleiste. Zeigen Sie die Werkzeugbahnen mit **Operations > Paths** an und wählen Sie die Drahtmodell-Darstellung im Menü Display unter **Display mode**. Sie können beide Schaltflächen wieder in die Leiste setzen. Klicken Sie mit der rechten Maustaste auf die Werkzeugleiste oder öffnen Sie **Settings > Viewport toolbar**, um eine Schaltfläche hinzuzufügen (weitere Ansichten, Projektion, Werkzeugbahnen, Drahtmodell, Generate, Simulate, Post), eine zu entfernen, eine nach links oder rechts zu verschieben oder die Standardschaltflächen wiederherzustellen. Die Leiste fasst bis zu 12 Schaltflächen. Die Auswahl wird für Sie gespeichert, nicht im Projekt. Die übrigen Werkzeuge (Move, Rotate, pick through, Orbit, Pan, Zoom, Weltachsen, Projektion) stehen im Menü Display in der Gruppe **Tools** ganz oben. In einer schmalen Ansicht schrumpft die Pill auf die Schaltfläche Display allein, und deren Menü listet die Schaltflächen der Werkzeugleiste als Zeilen auf. Sie bleibt bis zu einer Ansicht von 128 Punkten Breite und 260 Punkten Höhe sichtbar; darunter zeigt die Ansicht keine Pill und keinen Ansichtskompass.
- **Measure features** (eine Zeile der Gruppe **Look at** im Menü Display, die Taste **I** oder **Measure** in Search commands) öffnet das Panel **Measure**. Die Zeile ist abgehakt, solange das Werkzeug aktiv ist; wählen Sie sie oder drücken Sie erneut **I**, um das Werkzeug zu schließen. Klicken Sie auf eine Fläche, eine Kante oder einen Punkt eines Teils, einer Spannvorrichtung oder des Rohteils: Eine Auswahl liest das zugehörige Merkmal aus (Höhe, Flächeninhalt und Normale einer Fläche, Durchmesser und Tiefe einer Bohrung, Länge einer Kante, X Y Z eines Punkts), und eine zweite Auswahl ergänzt dX, dY, dZ, den geradlinigen Abstand und bei zwei parallelen ebenen Flächen den Spalt zwischen ihnen. Die Messwerte gelten im Werkstückkoordinatensystem der aktiven Aufspannung (Standard) oder in World und geben an, wie genau das Netz des Modells ist. Das Messen ändert nichts und fügt keinen Undo-Schritt hinzu. Über MCP liefert `measure` dieselben Messwerte.
- **Die Hinweiszeile** unter der Pill nennt die aktive Eingabe. Im Ruhezustand listet sie die Mausaktionen auf. Bei einer Touchscreen-Geste zeigt sie Tippen, Drehen mit einem Finger, Verschieben mit zwei Fingern und Zoomen durch Zusammen- oder Auseinanderziehen der Finger. Bei einer Geste auf einem Präzisions-Touchpad zeigt sie Verschieben und Zoomen durch Zusammen- oder Auseinanderziehen der Finger. Die Zeile nennt außerdem den Kameramodus, während ein Ziehen läuft.
- **Die Höhenlegende** oben links listet die Höhen des geöffneten Arbeitsgangs auf, jede mit ihrer Farbe und ihrem Wert. Eine Z-Höhe erscheint in der Ansicht als flache Ebene. Bei einem Arbeitsgang mit Rundachse erscheint eine Höhe, die ein Radius ist, als durchsichtiger Zylinder um die Drehachse, und ihr Wert beginnt mit "R".
- **Die Legende der Bewegungsarten** oben links listet die Bewegungsarten der Werkzeugbahnen auf, die die Ansicht zeigt (Feed/Vorschub, Plunge/Eintauchen, Rapid/Eilgang), jede mit ihrer Werkzeugbahnfarbe. Sie erscheint, wenn Werkzeugbahnen angezeigt werden und während eine Simulation läuft. Solange die Gruppe Heights eines Arbeitsgangs geöffnet ist, macht sie der Höhenlegende Platz, sodass die beiden Karten nie gleichzeitig angezeigt werden.
- **Richtungspfeile** auf einer Werkzeugbahn sind kleine ausgefüllte Pfeile in einer zweiten Farbe (Blaugrün im dunklen Ansichtsfenster). Ihre Größe bleibt bei jeder Zoomstufe etwa gleich, und eine lange Werkzeugbahn hat einen Pfeil für eine lange Strecke im Vorschub.
- **Der Ansichtskompass** oben rechts in der Ansicht hat sechs Achsenspitzen. Klicken Sie auf eine Spitze, um entlang dieser Achse zu blicken; klicken Sie erneut darauf, um von der entgegengesetzten Seite zu blicken. **Home** passt die gesamte Szene in die Ansicht ein, und Ziehen am Kompass bewirkt ein Drehen der Ansicht. Die isometrische Ansicht ist die Schaltfläche **Iso** der Symbolleiste. Eine Beschriftung unter dem Kompass nennt den aktiven Werkstücknullpunkt und die Ansicht.
- **Die Standardansicht** blickt von der Bedienerseite, von vorne und von oben (+X, -Y, +Z).
- Die Seite **WCS page** gibt im Hovertext einer ausgegrauten Vierteldrehungs-Schaltfläche an, warum diese ausgegraut ist. Die Zeilen Flip X, Flip Y und Flip Z sehen wie Schaltflächen aus.

### Aussehen und Kontrast

Die Oberfläche verwendet die Farbpalette von SolidCraft, die Schriften IBM Plex und dessen Kontrastregel: In den integrierten Themes hat der Fließtext einen Kontrast von mindestens 4.5:1 und sekundäre Beschriftungen von mindestens 3:1. Die Registerkarte des geöffneten Arbeitsgangs und die aktivierten primären Schaltflächen verwenden eine dunklere Akzentfüllung, damit ihre Beschriftungen diese Regel erfüllen. Die Pille **Donate** ist ein einfaches Steuerelement der Anwendungsleiste im Farbton der Leiste selbst, damit **Generate** die einzige primäre Aktion bleibt. Warnungen, Fehler und Erfolgsmeldungen behalten ihre eigenen Farben. Fenster, Dialoge und Menüs haben einen haarfeinen Rand, stärker abgerundete Ecken und einen Schatten, und die Formularelemente (Kontrollkästchen, Schaltflächen, Auswahllisten, Zahlenfelder) sind die des Kits; ein Zahlenfeld, das Sie ohne Eingabe verlassen, behält seinen exakten Wert.

Zeigen Sie mit der Maus auf eine Schaltfläche des Menübands, um zu lesen, was sie tut. Ein Arbeitsgang, der noch kein Werkzeug hat, ist nicht grau: Sein Tooltip sagt, was er braucht, zum Beispiel "Chamfer needs a chamfer mill or spot drill; add one in Tools" (Anfasen braucht einen Fasenfräser oder NC-Anbohrer; legen Sie einen unter Tools an), und ein Klick öffnet die Werkzeugbibliothek. Ein ausgegrauter Arbeitsgang nennt den Grund, zum Beispiel "No stock yet - set up stock first (Setup > Stock)" (noch kein Rohteil; legen Sie zuerst das Rohteil an).

Alle Tastenkürzel und Mausgesten für Windows, Linux und macOS finden Sie auf der Seite [Tastatur und Maus](@/guide/getting-started/keyboard-and-mouse.md).

### Die Startseite

Wenn Sie CamCraft ohne Angabe einer Datei starten, öffnet es das Projekt erneut, das beim letzten ordnungsgemäßen Beenden geöffnet war, sofern **Reopen the last project at start** aktiviert ist (Settings > Appearance). Andernfalls zeigt es anstelle der Bereiche die Startseite an. Die Seite listet Ihre zuletzt verwendeten Projekte auf, die neuesten zuerst. Klicken Sie auf ein Projekt, um es zu öffnen. Eine Projektdatei, die nicht mehr vorhanden ist, wird ausgegraut und mit **(missing)** gekennzeichnet; bewegen Sie den Mauszeiger darüber, um zu sehen, wo sie sich befand. Die Seite enthält außerdem **Open project…**, **New project** und **Back to the project**.

Die Schaltfläche **Home** in der Anwendungsleiste zeigt die Seite jederzeit wieder an. Drücken Sie sie erneut oder wählen Sie **Back to the project**, um zu Ihrem Dokument zurückzukehren. Die Seite schließt sich von selbst, wenn sich das Dokument ändert, zum Beispiel wenn ein Projekt geöffnet wird. Beim Öffnen eines Projekts von der Seite aus wird zuerst nachgefragt, wenn Sie nicht gespeicherte Änderungen haben, wie bei jedem Öffnen eines Projekts. **Help > About CamCraft** zeigt die Versionsnummer an.

### Ein Beispielprojekt öffnen

Ein Release-Paket liefert Beispielprojekte in einem Ordner `examples` neben dem Programm mit. Wählen Sie **File > Open example** und wählen Sie ein Projekt aus. Die Liste zeigt die Projektdateien (`.cc` und `.camproj`) in diesem Ordner in der Reihenfolge ihrer Namen. Enthält der Ordner keine, lautet der Eintrag **No example projects**. Der Eintrag fehlt, wenn der Ordner nicht vorhanden ist, und in der Browserversion. Beim Öffnen eines Beispiels wird zuerst nachgefragt, wenn Sie nicht gespeicherte Änderungen haben, wie bei jedem Öffnen eines Projekts.

### Eine Datei über die Befehlszeile öffnen

Die ausführbare Desktop-Datei akzeptiert eine Datei in der Befehlszeile:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Eine Modelldatei wird importiert; eine Projektdatei wird geöffnet. Optionen können zusätzlich zum Pfad angegeben werden. Eine nicht lesbare Datei, eine unbekannte Dateiendung oder mehrere Dateipfade führen zur Statusmeldung `open refused` und hinterlassen ein leeres Projekt. Unter [Befehlszeile](@/guide/automate/cli.md#open-a-file-in-the-window) finden Sie die unterstützten Dateiendungen und den Unterschied zum Programm ohne Oberfläche (headless). Ein Öffnen ohne Oberfläche eines Projekts, dessen verknüpfte Modelldatei sich seit dem letzten Speichern geändert hat, öffnet das Projekt dennoch: Die geänderte Datei wird erneut importiert, und das Öffnen gilt nicht als fehlgeschlagen.

### Was Sie nach dem Öffnen eines Dokuments sehen

Beim Öffnen eines Dokuments wird die Kamera auf das geöffnete Bauteil und Rohteil ausgerichtet, sodass das Drehen der Ansicht um das Bauteil erfolgt und nicht um den Zielpunkt der alten Ansicht. Drücken Sie jederzeit F, um erneut einzupassen. Bei einer Drehmaschine legt das Ansichtsfenster die Spindelachse von links nach rechts, mit dem Querschlitten nach oben (eine Dreh-Fräs-Maschine, also eine Drehmaschine mit angetriebenen Werkzeugen, behält die Ansicht für das Fräsen). Dies ändert nur die Ansicht, nicht den Werkstücknullpunkt und nicht das vom Postprozessor ausgegebene Programm.

### Update-Hinweise

Die Desktop-App prüft beim Start GitHub Releases, höchstens einmal in 24 Stunden. Wenn sie eine neuere Version findet, erscheint **Update available: vX.Y.Z** über der Ansicht. Wählen Sie den Eintrag aus, um die Versionshinweise in Ihrem Browser zu öffnen. Um die Prüfung beim Start abzuschalten, deaktivieren Sie **Check for updates** in den **Settings**.

### Über

**Settings** hat einen Abschnitt **Über**: was CamCraft ist, die Links zum Maintainer und zum Repository, **Version**, **Build time** und **Source commit** des Builds, Links zu den Hinweisen zu Drittanbieter-Software und zur CamCraft-Lizenz sowie eine Liste **Contributors** mit öffentlichen GitHub-Benutzernamen. Die Liste ist im Build gespeichert und wird offline angezeigt; ein Build ohne sie weist darauf hin. Bots, der Maintainer und Benutzernamen auf der Opt-out-Liste werden nicht aufgeführt. CamCraft ist unabhängig von Autodesk, dem die Marke HSMWorks gehört.

### Themes und Screenreader

Das Menüband, seine Gruppenbeschriftungen und der Browserbaum übernehmen ihre Größen und Farben aus dem Theme, sodass Text und Symbole sowohl in Horizon Day als auch in Teal Night gut lesbar sind. Die Zeilen des Browsers, ihre Augen-Umschalter und die Zeilen der Kontextmenüs haben Beschriftungen für die Barrierefreiheit, sodass ein Screenreader oder ein automatisierter Test sie benennen kann.

Die Theme-Liste auf der Seite **Appearance** der **Settings** führt zuerst **Dark** und **Light** auf, dann die integrierten Themes im Look von SolidCraft, etwa Nord, Gruvbox, Tokyo Night und SolidCraft 95. Die kurze Theme-Liste (**View > Theme**) endet mit **More themes…**, womit diese Seite geöffnet wird. Ein Theme ändert die Fenster, Menüs und Panels; die 3D-Ansicht behält den Hintergrund von Dark oder Light, sodass Werkzeugbahnen, Bewegungen und Warnungen in jedem Theme gleich aussehen. **Browse…** lädt eine Theme-Datei im eigenen Format von CamCraft oder im Theme-Format von SolidCraft. Ein Theme, das im aktiven Farbsehmodus nicht lesbar ist, wird bei der Auswahl abgelehnt, wobei die Meldung das Theme mit Namen nennt ("theme not selected: ..."), und es ändert sich nichts.

### Linienbreite und Kantenglättung

Öffnen Sie **Settings** in der Anwendungsleiste und wählen Sie dann **Graphics**, um festzulegen, wie das Ansichtsfenster zeichnet:

- **Line width** (1, 1.5, 2 oder 3 pt; 1.5 ist der Standard) legt die Breite von Werkzeugbahnen, Höhenebenen, Umrissen und Achsen fest. Diese Linien haben immer glatte Kanten.
- **Anti-aliasing** (Off, 2x oder 4x; 4x ist der Standard) glättet die Kanten von Modellen und Rohteil. 4x belegt den meisten Grafikspeicher; stellen Sie den Wert bei einem langsamen integrierten Grafikchip niedriger ein. Eine Stufe, die das Grafikgerät nicht anbietet, wird angezeigt, kann aber nicht gewählt werden.

Beide Einstellungen bleiben für den nächsten Start erhalten.

Das Fenster **Settings** hat links eine Seitenliste und ein Suchfeld, das eine Einstellung auf allen Seiten findet. Eine Auswahl wird sofort angezeigt, aber erst gespeichert, wenn Sie auf **Apply** oder **OK** klicken. **Cancel** oder Esc macht alle Änderungen rückgängig. **Restore page defaults** setzt die geöffnete Seite auf ihre Standardwerte zurück. Einstellungen sind nicht im Rückgängig-Verlauf enthalten.

## Die Karte Issues

Die **Issues card** ist das Info- und Fehlerfenster unter der Ansicht. Sie ist wie die anderen eine Karte des Panel-Hosts, Sie können sie also andocken, einklappen und frei schweben lassen. In einem neuen Layout ist sie anfangs geschlossen, und eine geschlossene Karte wird als Pille angezeigt. Ihre Registerzeile hat drei Registerkarten: **Issues** mit der Anzahl der offenen Probleme; **Jobs** mit der Anzahl der laufenden und wartenden Generierungen; und **Checks**. Die Karte öffnet sich mit Issues.

### Issues

Die Registerkarte Issues hat eine Zeile für jedes offene Problem. Jede Zeile ist eine Berichtskarte: Ihr Titel ist die Ursache in einem Satz, ihr Untertitel das Wort für ihre Stufe (failed, stale, review oder note), und sie hat eine Schaltfläche zur Behebung. Klappen Sie eine Zeile auf, um die Details zu sehen; **Copy details** kopiert die vollständige Ursache, und die Ursache steht auch im Hovertext der Zeile. Die Schaltfläche **Report** der Karte öffnet das Fenster zum Melden eines Problems. Ihre Schaltfläche **Delete** löscht nichts: Ein Problem verschwindet, wenn seine Ursache behoben ist, und die Statuszeile weist darauf hin. Fehlgeschlagene Zeilen stehen an erster Stelle, und die Zahl auf der Registerkarte zählt alle Zeilen.

| Die Ursache | Die Schaltfläche | Was sie bewirkt |
|---|---|---|
| Das Werkzeug passt nicht zum Arbeitsgang | **Choose tool** | Öffnet die Seite des Arbeitsgangs bei seiner Zeile Tool (Werkzeug) |
| Der Postprozessor lehnt den Arbeitsgang ab | **Show warnings** | Öffnet die Seite des Arbeitsgangs |
| Die letzte Erzeugung des Arbeitsgangs ist fehlgeschlagen (ein gespeicherter Zustand Failed, siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md)) | **Regenerate** | Erzeugt den Arbeitsgang erneut, wie dessen Schaltfläche Generate |
| Ein Fenster **Post refused** ist offen | **Show refusal** | Holt dieses Fenster in den Vordergrund |
| Die Werkzeugbahn ist veraltet | **Regenerate** | Erzeugt den Arbeitsgang erneut, wie dessen Schaltfläche Generate |
| Der Arbeitsgang hat Warnungen, die zu lesen sind | **Show warnings** | Öffnet die Seite des Arbeitsgangs |
| Der Arbeitsgang hat nur Hinweise zum Eintauchen | **Show warnings** | Öffnet die Seite des Arbeitsgangs |
| Eine Aufspannung hat keine Maschine | **Choose machine** | Öffnet die Seite Machine dieser Aufspannung |

Ein Arbeitsgang, der nie erzeugt wurde, hat keine Zeile; der Browser zeigt ihn als **never** an. Die Zeilen lesen denselben Arbeitsgangstatus wie der Browser, das Band Properties und die Statuszeile, sodass die vier einander nie widersprechen. Die Karte ist die einzige Stelle, die den Grund eines Fehlschlags nennt: Eine fehlgeschlagene Erzeugung öffnet die Karte bei ihrer Zeile, und das Band und die Zeile im Browser verweisen darauf. Eine Zeile zu einer Ablehnung bleibt stehen, nachdem Sie das Dokument bearbeitet haben, und ergänzt "The document has changed since." (Das Dokument wurde seitdem geändert.) Die Zeile verschwindet, wenn ein Lauf des Postprozessors erfolgreich ist, wenn Sie das Fenster **Post refused** schließen oder wenn Sie ein anderes Dokument öffnen oder beginnen.

### Jobs

Die Registerkarte Jobs hat eine Zeile für die laufende Erzeugung: den Arbeitsgang, die bisherige Laufzeit, den Fortschritt (in Prozent oder als Schritt, wenn der Generator keine Gesamtzahl angibt), einen Fortschrittsbalken und **Cancel**. Jeder wartende Job hat eine Zeile, ebenfalls mit **Cancel**. Cancel in einer Zeile stoppt nur diesen Job, und die Warteschlange läuft weiter; **Cancel generation** in der Einblendung der Ansicht stoppt weiterhin den laufenden Job und verwirft die Warteschlange. Darunter listet die Registerkarte die fehlgeschlagenen und abgelehnten Arbeitsgänge auf (bei jedem steht "see Issues" (siehe Issues)), außerdem einen Fehlschlag, den kein Arbeitsgangstatus festhält, mit seiner vollständigen Ursache, sowie die zuletzt erzeugten und abgebrochenen Abschlüsse. Die Beschriftung der Registerkarte zählt fehlgeschlagene und abgelehnte getrennt, zum Beispiel "Jobs 0 · 1 failed". Ein laufender Postprozessor steht in der ersten Zeile.

### Checks

Die Registerkarte Checks hat drei Zeilen: **Collision**, **Machine travel** und **Fixture**. Jede zeigt passed (bestanden), failed (fehlgeschlagen) oder did not run (nicht ausgeführt) an. Eine Prüfung ist nur dann bestanden, wenn jeder Arbeitsgang eine aktuelle Werkzeugbahn hat und nichts gefunden wurde; andernfalls wurde sie nicht ausgeführt und gibt an, wie viele. Ohne Maschine wurden die Prüfungen für Verfahrweg und Spannvorrichtung nicht ausgeführt. Die Zeile Fixture zählt ihre Körper. Wenn sie keine Kollision findet und einen Körper überspringt, zeigt sie **partly checked** und "Not checked: ghost (no geometry to read)." (Nicht geprüft: ghost (keine lesbare Geometrie).) Eine fehlgeschlagene Prüfung erscheint in der Beschriftung der Registerkarte ("Checks · 1 failed"). Die Sperre vor dem Postprozessor gilt weiterhin.

### Die Issues-Pille

Wenn Sie die Karte einklappen oder schließen, wird sie zur **Issues-Pille** unten links in der Ansicht. Die Pille zeigt "Issues" und dann ein Symbol und die Anzahlen als Text, zum Beispiel "1 failed · 1 note". Ein offenes Fenster **Post refused** wird getrennt als "refused" gezählt, sodass die Anzahl bei "failed" den fehlgeschlagenen und abgelehnten Arbeitsgängen in der Browser-Pille entspricht. Ein Klick auf die Pille öffnet die Karte wieder. Die Schaltfläche zum Schließen der Pille löscht sie nicht ("Issues cannot be cleared" (Issues können nicht gelöscht werden)): Die Issues verschwinden, wenn ihre Ursachen behoben sind.

<a id="a-first-toolpath"></a>

## Eine erste Werkzeugbahn

1. **Ein Modell importieren.** Wählen Sie **File > Import model…** und dann eine STL-, OBJ- oder STEP-Datei. Wenn ein importiertes Netz Löcher hat, gibt es auf der Seite des Modells **Repair mesh**; diese Funktion verschmilzt Eckpunkte, füllt Löcher und meldet, was sie geändert hat. Geschlossene STL- und OBJ-Hüllen, deren Umlaufsinn nach innen zeigt, werden beim Import nach außen gedreht, sodass ihre Volumenkörperprüfungen die Außenseite des Teils verwenden. Eine geschlossene STEP-Hülle, deren Vernetzung fehlende Wände ergibt, kann als **Incomplete** zum Ansehen und für die Einrichtung geladen werden. Ihre Seite nennt das Loch; jeder Arbeitsgang darauf wird beim Postprozessor abgelehnt. Exportieren Sie ein fehlerfreies Modell erneut oder importieren Sie eine STL-Datei; ein höheres Facettenbudget repariert fehlende Wände nicht.
2. **Das Rohteil festlegen.** Klicken Sie auf {{ <icon name="tree-stock" /> }} **Stock**. Das Rohteil ist ein Quader, ein Zylinder oder eine Kopie eines Modells.
3. **Den Werkstücknullpunkt setzen.** Klicken Sie auf {{ <icon name="tree-wcs" /> }} **Origin**, um das Werkstückkoordinatensystem (WCS) festzulegen, in dem das Programm geschrieben wird.
4. **Ein Werkzeug hinzufügen.** Klicken Sie auf {{ <icon name="tools" /> }} **Tools**, dann auf **New...** und **New tool…**. Geben Sie Typ und Größe des Fräsers ein und wählen Sie dann **Add tool**. Siehe [Werkzeuge und Werkzeugbibliotheken](@/guide/set-up/tools.md) zu Werkzeughaltern, Werkzeugnummern sowie Import und Export von `.camtools`-Bibliotheken.
5. **Einen Arbeitsgang hinzufügen.** Wählen Sie einen aus einer Arbeitsganggruppe, zum Beispiel {{ <icon name="op-face" /> }} **Face** in der Gruppe 2D. Seine Seite öffnet sich mit den Registerkarten: Geometry, Heights, Passes, Lead in / Lead out, Feeds (und Machine bei einigen Arten). Eine Art zeigt nur die Registerkarten, für die sie Einstellungen hat.
6. **Erzeugen.** Klicken Sie unten auf der Seite auf {{ <icon name="act-generate" /> }} **Generate**. **Apply** übernimmt geänderte Einstellungen, ohne zu erzeugen; **Clear toolpath** entfernt die Werkzeugbahn, behält aber den Arbeitsgang.
7. **Prüfen.** Verwenden Sie {{ <icon name="act-simulate" /> }} **Simulate**, um das Programm am Rohteil abzuspielen, und {{ <icon name="tree-stock" /> }} **Deviate**, um das bearbeitete Rohteil mit dem Modell zu vergleichen.
8. {{ <icon name="device-floppy" /> }} **Save**: Speichern Sie das Projekt (`.cc`), und {{ <icon name="act-post" /> }} [geben Sie es über den Postprozessor aus](@/guide/check-and-post/posting.md).

Weitere Aufgaben: [Häufige Arbeitsabläufe](@/guide/getting-started/workflows.md).

Vollständige erste Teile auf jeweils einer Maschine: [Ihr erstes Teil auf der Portalfräse](@/guide/getting-started/first-router-part.md) (ein Fräsauftrag in Plattenmaterial) und [Ihr erstes 4-axis-Teil](@/guide/getting-started/first-4axis-part.md) (indexierte 3+1-Bearbeitung auf einer Tormach 770MX mit einem microARC 4). Auf derselben Maschine gibt [Ihr erstes kontinuierliches 4-axis-Programm](@/guide/getting-started/first-continuous-4axis-part.md) ein Programm, das A während der Vorschubbewegungen dreht, über den Postprozessor aus und fährt es im Luftschnitt ab.

## Rückgängig

Jede Änderung am Dokument ist ein Befehl, daher gehen Sie mit Ctrl+Z und Ctrl+Y (Cmd+Z und Cmd+Y unter macOS) schrittweise durch Importe, Rohteil, Werkzeuge, Einstellungen der Arbeitsgänge und Aufspannungen. Themenwechsel, das Bewegen der Ansicht, das Überfahren mit der Maus und die Wiedergabeposition der Simulation gehören nicht zum Verlauf.

Bevor Sie ein Modell importieren, lesen Sie [Einheiten und Koordinaten](@/guide/reference/units-and-coordinates.md): Eine STL- oder OBJ-Datei hat keine Einheit, und ein Fehler um den Faktor 25.4 wird leicht übersehen.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
