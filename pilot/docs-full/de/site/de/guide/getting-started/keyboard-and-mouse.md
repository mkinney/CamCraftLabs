+++
title = "Tastatur und Maus"
description = "Alle Tastenkürzel und Zeigergesten für Windows, Linux und macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Seite listet die Tasten und Zeigergesten auf, die CamCraft heute belegt. Jede Zeile wurde mit dem Code abgeglichen. Die Tasten verwenden die Befehlstaste der Plattform: Ctrl unter Windows und Linux, Cmd unter macOS. Wo in einer Zeile **Control** steht, ist auf jeder Plattform die physische Control-Taste gemeint, nicht Cmd. Alles, was in keiner Tabelle steht, finden Sie unter [Noch nicht belegt](#not-bound-yet).

## Datei und Bearbeiten

| Aktion | Windows/Linux | macOS |
|---|---|---|
| Neues Dokument | Ctrl+N | Cmd+N |
| Modell öffnen | Ctrl+I | Cmd+I |
| Projekt öffnen | Ctrl+O | Cmd+O |
| Speichern | Ctrl+S | Cmd+S |
| Speichern unter | Ctrl+Shift+S | Cmd+Shift+S |
| Das Programm mit dem Postprozessor ausgeben | Ctrl+P | Cmd+P |
| Beenden | Ctrl+Q | Cmd+Q (Quit im App-Menü bewirkt dasselbe) |
| Rückgängig | Ctrl+Z | Cmd+Z |
| Wiederholen | Ctrl+Y oder Ctrl+Shift+Y | Cmd+Y oder Cmd+Shift+Y |
| Ausgewählten Arbeitsgang kopieren | Ctrl+C | Cmd+C |
| Kopierten Arbeitsgang einfügen | Ctrl+V | Cmd+V |
| Ausgewähltes Element löschen | Delete | Fn+Delete (die Taste zum Vorwärtslöschen; nicht auf Hardware geprüft) |
| Eingetippten Wert übernehmen (Parameterfelder und Felder für das Schrittbudget) | Enter | Enter (Return) |

Neu, Öffnen, Speichern, Ausgabe über den Postprozessor, Beenden, Kopieren, Einfügen und Löschen bewirken nichts, solange ein Textfeld die Tastatureingabe hat. So öffnet ein getippter Buchstabe nie einen Dialog. Rückgängig und Wiederholen funktionieren überall.

Die Tasten, die das Dokument hinter einem Fenster ändern (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P und I), bewirken auch nichts, solange ein Bibliotheks-, Editor-, Einstellungs- oder Eingabefenster geöffnet ist, etwa die Werkzeugbibliothek, und die Statuszeile nennt das Fenster, das die Taste belegt; die Dateitasten (New, Open, Save, Post, Quit) funktionieren weiterhin.

## Fenster und Abfragen

Escape schließt das oberste Fenster eines Stapels: **Tips**, **Keyboard shortcuts**, **Panel setups**, die Eingabe **Set API key** und ähnliche Fenster. Ein Tastendruck schließt ein Fenster, nie das darunterliegende, und Escape wartet, solange eine Abfrage offen ist. Beim Schließen der Eingabe **Set API key** wird nichts gespeichert.

Enter beantwortet nie eine Abfrage, die eine Entscheidung verlangt. Klicken Sie in **Unsaved changes** auf **Save**, **Don't Save** oder **Cancel**; klicken Sie in der Abfrage zum Überschreiben auf **Save As**, **Overwrite** oder **Cancel**. Escape und die Schließen-Schaltfläche bedeuten **Cancel**.

## Arbeitsgänge

| Aktion | Windows/Linux | macOS |
|---|---|---|
| Ausgewählten Arbeitsgang generieren | Ctrl+G | Cmd+G |
| Simulieren | Ctrl+M | Cmd+M |
| Befehle suchen (außerhalb eines Textfelds) | S | S |

## Ansicht

| Aktion | Windows/Linux | macOS |
|---|---|---|
| Gesamte Szene einpassen | F | F |
| Zwischen perspektivisch und orthografisch umschalten | P | P |
| Ansicht um 15 Grad drehen | Pfeiltasten: Links, Rechts, Auf oder Ab | Ebenso |
| Ansicht um 90 Grad drehen | Shift mit einer Pfeiltaste | Ebenso |
| Um den Faktor 1.25 vergrößern oder verkleinern, um die Mitte der Ansicht | PageUp oder PageDown | Ebenso |
| Merkmale messen: aktivieren oder schließen (außerhalb eines Textfelds) | I | I |
| Skalierung der Oberfläche vergrößern | Ctrl+Plus oder Ctrl+Equals | Cmd+Plus oder Cmd+Equals |
| Skalierung der Oberfläche verkleinern | Ctrl+Minus | Cmd+Minus |
| Skalierung der Oberfläche zurücksetzen | Ctrl+0 | Cmd+0 |

## Maus im Ansichtsfenster

| Aktion | Windows/Linux | macOS |
|---|---|---|
| Drehen | Mit der linken Taste ziehen (ab einer Mausbewegung von mehr als 4 px) oder mit der mittleren Taste ziehen | Ebenso. Ziehen mit der mittleren Taste erfordert eine mittlere Maustaste |
| Verschieben | Mit der rechten Taste ziehen | Ebenso |
| Zoomen | Mausrad mit Zeilen- oder Seitenschritten, zum Mauszeiger hin (siehe die Radeinstellungen unten) | Ebenso |
| Auswählen (ein Modell oder in den jeweiligen Modi eine Fläche, Kante oder einen Eckpunkt) | Linksklick ohne Ziehen | Linksklick ohne Ziehen |
| Über den Ansichtskompass auf eine Standardansicht springen | Linksklick auf eine Achsenspitze (erneut klicken für die Gegenseite) | Ebenso |
| Alles einpassen über den Ansichtskompass | Linksklick auf **Home** | Ebenso |
| Über den Ansichtskompass drehen | Auf dem Kompass ziehen | Ebenso |

Die Einstellungen für das Mausrad finden Sie in **Settings > Navigation**, unter der Mausbelegung:

- **Reverse zoom direction**: standardmäßig aus. Die Option kehrt das Zoomen mit Rad, Pinch-Geste und Ziehen um. **SolidWorks** schaltet sie ein, wenn Sie diese Belegung wählen.
- **Zoom to the cursor**: standardmäßig ein. Ist die Option aus, wird um die Mitte der Ansicht gezoomt.
- **Mouse wheel zoom speed**: standardmäßig 1.00x, von 0.25x bis 4.00x. Der Wert skaliert jede Raste des Mausrads.
- **Smooth wheel zoom**: standardmäßig ein. Ist die Option aus, wird jede Raste in einem einzigen Bild ausgeführt.

Die Pfeiltasten sowie die Tasten PageUp und PageDown wirken nur, wenn sich der Mauszeiger über der Ansicht befindet, kein Feld oder Bedienelement den Tastaturfokus hat und kein Menü oder Popup geöffnet ist. Eine laufende Simulation behält die Pfeiltasten für sich. Eine geöffnete Simulation behält PageUp und PageDown für sich.

Die Zeilen Drehen und Verschieben beschreiben CamCrafts eigene Mausbelegung, den Standard. Um zu ändern, was die mittlere und die rechte Taste tun, öffnen Sie **Settings > Navigation** und wählen eine **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD oder HFSS. Die Liste ist dieselbe wie bei SolidCraft, sodass beide Programme eine Belegung verwenden können. Die Zeile unter der Liste beschreibt, was die Maus tut, und die Hinweiszeile in der Ansicht richtet sich nach der Belegung. Ziehen mit der linken Taste dreht in jeder Belegung, außer die Belegung gibt diesem Ziehen bei gehaltenem Shift oder Alt eine andere Aktion. Die Wahl wird für Sie gespeichert, nicht im Projekt.

Die Schaltflächen Orbit, Pan und Zoom rasten ein Werkzeug für eine **physische Maus** ein. Das Werkzeug übernimmt das Ziehen mit jeder Maustaste. Direkte Berührung und Gesten auf Präzisions-Touchpads verwenden dieses eingerastete Mauswerkzeug nicht.

Ein einfacher Klick auf eine leere Stelle im Modellmodus hebt die Auswahl auf. Ein Rechtsklick im Ansichtsfenster öffnet kein Menü; er beginnt das Rechtsziehen der Mausbelegung (standardmäßig Verschieben). Ein Rechtsklick ohne Bewegung bewirkt daher nichts.

## Touchscreen und Touchpad

Auf einem Touchscreen wählt ein Antippen aus, und Ziehen mit einem Finger dreht, wie die linke Taste. Zwei Finger verschieben die Ansicht, und eine Pinch-Geste zoomt um die Mitte der Geste. Eine Berührungsgeste behält die Ansicht, bis der letzte Finger abgehoben wird. So löst das Abheben eines Fingers nie versehentlich ein Drehen oder eine Auswahl aus.

Auf einem Windows-Präzisions-Touchpad verschiebt eine Bewegung mit zwei Fingern die Ansicht, und eine Pinch-Geste zoomt zum Mauszeiger hin. Ein Mausrad zoomt weiterhin wie bisher.

Während eine Geste läuft, zeigt die Hinweiszeile in der Ansicht die Bedienung per Touch oder Touchpad anstelle der Mausbedienung ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom") (Touch: Antippen zum Auswählen, Drehen mit einem Finger, Verschieben mit zwei Fingern, Zoomen mit Pinch-Geste). Diese Bewegungen ändern nur die Ansicht: Sie sind keine Rückgängig-Schritte.

Ein eingerastetes Mauswerkzeug ändert diese Aktionen per Touch und Touchpad nicht. Ein Mausrad, dessen Eingabe als zeilen- oder seitenweises Scrollen ankommt, behält die Zoom-Aktion der Maus. Solange Finger auf dem Bildschirm sind, gehört die Eingabe der direkten Berührung, sodass ein künstlich erzeugtes Scrollen kein zweites Verschieben oder Zoomen hinzufügen kann.

## Verschieben und Drehen in der Leiste des Ansichtsfensters

Wenn die Griffe für Move oder Rotate aktiv sind, halten Sie beim Ziehen eines Griffs **Shift** gedrückt, um im **Snap**-Schritt der Leiste einzurasten. Der anfängliche Schritt zum Verschieben ist 1 mm; der anfängliche Schritt zum Drehen ist 90 Grad. Passen Sie Snap an den Auftrag an. Verschiebewege werden in den angezeigten Einheiten des Dokuments angegeben; Winkel in Grad.

Um einen Wert einzutippen, wählen Sie in der Leiste des Ansichtsfensters X, Y oder Z, geben einen Abstand oder Winkel mit Vorzeichen ein und drücken dann **Enter** oder wählen **Set**. Sind beide Griffsätze sichtbar, wählen Sie zuerst **Move value** oder **Rotate value**. Der Wert ist eine relative Verschiebung oder Drehung, keine Koordinate im Absolutmaß. Eine gültige Eingabe verwendet denselben rückgängig zu machenden Befehl wie das Ziehen eines Griffs. Eine ungültige oder nicht endliche Eingabe wird abgelehnt, ohne das Teil zu bewegen.

## Zusatztasten beim Auswählen

Im Flächen-, Kanten- und Eckpunktmodus werden Auswahlen im Ansichtsfenster zur Geometrie des geöffneten Arbeitsgangs hinzugefügt. Ein einfacher Klick ersetzt die Auswahl.

| Aktion | Windows/Linux | macOS |
|---|---|---|
| Auswahl durch dieses Element ersetzen | Klick | Klick |
| Eine Fläche, einen Eckpunkt oder eine Kante zur Auswahl hinzufügen | Ctrl+Klick oder Shift+Klick | Cmd+Klick oder Shift+Klick |
| Eine Kante hinzufügen oder entfernen, wenn sie bereits ausgewählt ist (Kantenmodus) | Ctrl+Klick oder Shift+Klick | Cmd+Klick oder Shift+Klick |
| Die gesamte Flächenschleife auswählen, auf der die Kante liegt (Kantenmodus) | Doppelklick auf die Kante | Doppelklick auf die Kante |
| Ein einzelnes Netzsegment statt der ganzen Kette auswählen (Kantenmodus, Begrenzungen) | Alt+Klick | Option+Klick |
| Eine Kante aus der Auswahl entfernen | Ctrl+Klick oder Shift+Klick auf die ausgewählte Kante | Cmd+Klick oder Shift+Klick auf die ausgewählte Kante |

Dies sind die Auswahlgesten von SolidCraft.

Bei einer Begrenzung schaltet Ctrl oder Shift (Cmd oder Shift unter macOS) eine Auswahl um, ein Doppelklick auf eine Kante schließt die Auswahl um deren Flächenschleife, und Alt nimmt ein einzelnes Segment, mit denselben Tasten wie oben. Ein Doppelklick auf eine Fläche nimmt die tangentialen Flächen. Ein Klick mit Ctrl, Cmd oder Shift auf eine bereits ausgewählte Fläche oder einen bereits ausgewählten Eckpunkt nimmt das Element wieder aus der Auswahl, wie bei einer Kante.

Unter macOS ist Cmd (die Befehlstaste der Plattform) die Zusatztaste zum Auswählen, sodass Control für seine Bedeutung als Sekundärklick frei bleibt.

## Flächen oder Kanten mit einem Rahmen auswählen

Öffnen Sie einen Arbeitsgang und wählen Sie den Auswahlmodus Face (Flächen) oder Edge (Kanten). Halten Sie Ctrl oder Shift (Cmd oder Shift unter macOS) gedrückt und ziehen Sie mit der linken Taste, um Merkmale zu seiner Geometrie hinzuzufügen. In einer mit SolidCraft gemeinsamen Mausbelegung (jede außer CamCrafts eigener und OpenSCAD) zieht auch einfaches Linksziehen auf einer leeren Stelle den Rahmen auf, und die linke Taste bewegt keine Kamera, wie in SolidCraft. In CamCrafts eigener Belegung dreht einfaches Linksziehen. Diese Geste ist nicht verfügbar, solange eine andere Geometrieauswahl aktiv ist: Solange die Auswahl eines Startpunkts oder Werkzeugaustrittspunkts oder eine andere Auswahl läuft, zieht das Ziehen keinen Rahmen auf und ersetzt nie die Bearbeitungsgeometrie des Arbeitsgangs.

Ziehen Sie nach rechts, um Merkmale auszuwählen, die vollständig im Rahmen liegen. Ziehen Sie nach links, um Merkmale auszuwählen, die im Rahmen liegen oder ihn berühren. Verdeckte Merkmale sind ausgeschlossen, außer **Pick through** ist eingeschaltet. Die Auswahl fügt einen Rückgängig-Schritt hinzu.

## Rechtsklickmenüs

| Aktion | Windows/Linux | macOS |
|---|---|---|
| Arbeitsgang im Browser: sein Menü (Befehle und die Liste zum Ändern des Typs) | Rechtsklick auf die Zeile | Control-Klick oder Klick mit zwei Fingern |
| Modell im Browser: als Spannvorrichtung verwenden oder nicht mehr verwenden | Rechtsklick auf die Zeile | Ebenso |
| Zeile Operations (Arbeitsgänge) einer Aufspannung: Paste (Einfügen) | Rechtsklick auf die Zeile | Ebenso |
| Schaltfläche eines Arbeitsgangs im Menüband: anheften oder lösen | Rechtsklick auf die Schaltfläche | Ebenso |
| Eine Zeile mit einer Fehlermeldung auf einer Seite oder in einem Dialog: Copy message | Rechtsklick auf die Zeile | Ebenso |

## Screenreader und Reihenfolge der Felder

Jedes Eingabefeld auf den Seiten der Arbeitsgänge hat einen zugänglichen Namen für Screenreader: die Beschriftung seiner Zeile. Die Felder einer Arbeitsgangseite folgen der Reihenfolge, in der Tab und Enter durch die Felder springen. Dazu gehören die Anzahl der Stege und der Kegelwinkel beim Drahterodieren, die Vektoren und Umläufe der Planetärbewegung beim Senkerodieren, die EDM-Bedingung, die Anzahl der Durchgänge beim Entgraten und die optimale Last.

In einem schmalen Bereich Properties, zum Beispiel bei 1280 x 720, bleiben die Schaltfläche **Set** des STEP-Facettenbudgets und die Schaltfläche **Edit** der Werkzeugliste der Aufspannung erreichbar.

<a id="not-bound-yet"></a>

## Noch nicht belegt

Für Folgendes gibt es in der App derzeit keine Tasten- oder Mausbelegung:

- Ctrl mit den Pfeiltasten zum Verschieben der Ansicht.
- Ein Tastenkürzel für Paths und Deviate oder für die Befehle der Gruppe Setup (Setup (Aufspannung), Stock (Rohteil), Origin (Nullpunkt), Tools (Werkzeuge)).
- Alles auswählen (Cmd+A oder Ctrl+A) außerhalb eines Textfelds.
- In der Standard-Mausbelegung: Verschieben der Ansicht durch Ziehen mit Ctrl, Shift oder Alt oder mit der mittleren Taste allein. Andere Belegungen bieten dies.
- Escape oder Enter im Maschineneditor und im Editor für die Werkzeugform. Beide enthalten einen Entwurf, den Sie eintippen, deshalb wird er durch keine Taste übernommen oder verworfen: Verwenden Sie **Apply**, **Revert to mounted** oder die Schaltfläche zum Schließen.
- Ein Mittelklick ohne Ziehen (er bewirkt nichts).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
