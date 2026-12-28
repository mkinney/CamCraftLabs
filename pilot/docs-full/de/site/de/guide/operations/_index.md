+++
title = "Arbeitsgänge"
description = "Die Arten von Arbeitsgängen, ihre Registerkarten mit Einstellungen und das Erzeugen von Werkzeugbahnen."
sort_by = "weight"
weight = 3
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Ein Arbeitsgang ist ein Bearbeitungsschritt: ein Werkzeug, ein zu bearbeitender Bereich und die Art, wie der Schnitt erfolgt. Das Menüband zeigt die Gruppen von Arbeitsgängen, die die eingerichtete Maschine ausführen kann. Daher hat ein Dokument für eine Fräsmaschine keine Arbeitsgänge zum Drehen und ein Dokument für eine Drehmaschine kein 3D-Fräsen. Eine Dreh-Fräsmaschine (eine Drehmaschine mit angetriebenen Werkzeugen) zeigt beides.

## Arten von Arbeitsgängen

| Gruppe | Arbeitsgänge |
|---|---|
| Fräsen 2D | Planfräsen, Kontur, Tasche, Nut, Trochoidale Nut, Nut-Hinterschneidung, Nachfahren, Adaptiv, Versatz, Gravieren, V-Carve, Fase, Zirkular, Gewinde |
| Fräsen 3D | 3D-Tasche, 3D-Schlichten, Entgraten |
| Bohren | Bohren, Aufbohren, Messen mit Messtaster |
| Mehrachsbearbeitung | 5-Achs-Kontur, 5-Achs-Parallel, Swarf, Erw. Swarf, Drehtisch-Kontur, Drehtisch-Parallel, Drehtisch-Versatz, Drehtisch-Flow, Drehtisch-Geführt, Mehrachsiges Schruppen, 5-Achs-Flow, Mehrachsige Kontur, Mehrachsiges Entgraten |
| Drehen | Plandrehen, Profil-Schruppen, Profil-Schlichten, Einstich-Schruppen, Einstich-Schlichten, Abstechen, Gewindedrehen, Fase, Kegel, Mehrfachdurchgang, Formdrehen, Innenausdrehen |
| Plasma | Plasma-Kontur, Körnen |
| Drahterodieren | Draht-Kontur |
| Senkerodieren | Senkerodieren, Seitenerodieren |
| Wasserstrahl | Wasserstrahl-Kontur |
| Laser | Laser-Kontur |

Jede Art des 3D-Fräsens hat einen eigenen Abschnitt mit Einstellungen, Standardwerten und häufigen Ablehnungen unter [Arbeitsgänge zum 3D-Fräsen](@/guide/operations/operations-3d.md).

Manche Arten bieten mehrere Strategien. Die 3D-Arten umfassen adaptives Schruppen je Ebene, Waterline, Parallel, Scallop, radial, Spirale, Morph, Flow, Pencil und das Schlichten steiler und flacher Bereiche. Der Arbeitsgang Bohren umfasst die Bearbeitungszyklen zum Anbohren, Bohren, Bohren mit Spanentleerung, Tiefbohren, Gewindebohren und Aufbohren, und **Detect holes** findet die Bohrungen im Modell für Sie. Arbeitsgänge zum Fräsen können auf einer Maschine, die das Schwenken ermöglicht, auch indexiert (3+2) auf eine geneigte Ebene angestellt werden.

Jede Art des 2D-Fräsens und der Bohrungsbearbeitung hat einen eigenen Abschnitt mit Einstellungen, Standardwerten und häufigen Ablehnungen unter [Arbeitsgänge zum 2D-Fräsen](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Die Registerkarten mit den Einstellungen

Die Seite eines Arbeitsgangs gruppiert seine Einstellungen auf Registerkarten. Eine Art zeigt nur die Registerkarten, für die sie Einstellungen hat. 2D-Kontur ist die Ausnahme: Ihre Seite ist eine einzelne Spalte aus einklappbaren Gruppen mit einer Statusleiste oben (siehe [2D-Kontur](@/guide/operations/operations-2d.md#2d-contour)).

Die Registerkarten sind:

- **Geometry:** das Werkzeug und das Ziel des Schnitts. Wählen Sie Flächen, Kanten oder Konturschleifen im Ansichtsfenster und legen Sie dann Einschluss, Versatz, Verlängerung sowie zusätzliche oder offene Begrenzungen fest, sofern die Art einen Bereich hat. Wenn **Source** auf Selection steht, erscheint die Schaltfläche **Align WCS (3-2-1)** nur bei Arten, die eine Auswahl von Bezugselementen annehmen (eine ebene Fläche, eine gerade Kantenkette und einen Eckpunkt oder eine Bohrung). Drehtisch-Flow, Drehtisch-Geführt, Mehrachsige Kontur, Draht-Kontur, Senkerodieren und Seitenerodieren nehmen keine solche Auswahl an und zeigen daher keine Schaltfläche.
- **Heights:** die Höhen für Sicherheitsabstand, Rückzug, Oberseite und Unterseite sowie der jeweilige Bezug, von dem aus gemessen wird.
- **Passes:** seitliche Zustellung, Schnitttiefe, Aufmaß und die eigenen Strategieeinstellungen der Art.
- **Lead in / Lead out:** wie das Werkzeug eintritt, sich zwischen den Ebenen bewegt und den Schnitt verlässt, sowie die Verbindungsbewegungen zwischen den Schnitten.
- **Feeds:** Drehzahl und Vorschübe.
- **Machine:** nur bei den wenigen Arten, die eine eigene Maschinenfunktion ansteuern.

Änderungen auf einer Seite bleiben ausstehend, bis Sie auf **Apply** oder {{ <icon name="act-generate" /> }} **Generate** klicken. **Close** und ein Wechsel auf eine andere Seite übernehmen sie ebenfalls; **Discard edits** im Menü für weitere Befehle der Seite verwirft sie. Übernommene Änderungen lassen sich mit Ctrl+Z (Cmd+Z unter macOS) rückgängig machen.

Jede Art des Drehens hat einen eigenen Abschnitt mit Einstellungen, Standardwerten und häufigen Ablehnungen unter [Arbeitsgänge zum Drehen](@/guide/operations/operations-turning.md).

## Was ein Klick auswählt

**Pick**-Schaltflächen haben im Ruhezustand eine schwache Auswahltönung. Eine aktivierte Schaltfläche verwendet die volle Auswahlfarbe und einen Umriss. Das kennzeichnet das aktive Auswahlziel. Bewegen Sie den Mauszeiger über eine ausgewählte Fläche, Kante oder Ecke im Ansichtsfenster, um ihre Zeile auf der Registerkarte Geometry hervorzuheben.

Jede Seite, die eine Auswahl aus dem Ansichtsfenster annimmt (Geometrie des Arbeitsgangs, Begrenzungen, Ausrichtung der Aufspannung, Verknüpfungen der Spannvorrichtung, der Werkstücknullpunkt), folgt derselben Regel:

- **Eine Fläche ist die ganze Fläche.** Ein Klick an eine beliebige Stelle einer ebenen Fläche oder einer glatten gekrümmten Wand wählt sie vollständig aus, niemals eines der Dreiecke, mit denen das Modell gezeichnet wird.
- **Ein Klick wählt eine Fläche; ein Doppelklick wählt die tangentialen Flächen.** Ein einfacher Klick wählt die eine Fläche unter dem Mauszeiger. Ein Doppelklick fügt die Flächen hinzu, die ohne Knick an sie anschließen (eine Verrundung und die Wände, die sie verbindet), im selben Rückgängig-Schritt wie der erste Klick. Der Hinweis im Flächenmodus sagt das: "Click: one face · Double-click: tangent faces" (Klick: eine Fläche · Doppelklick: tangentiale Flächen). Eine Rahmenauswahl wählt für jede ebene oder gekrümmte Fläche ein Element. **Do not touch** folgt derselben Regel: Ein Klick schützt eine Fläche, und ein Doppelklick schützt das tangentiale Flächenband.
- **Eine Kante ist eine echte Modellkante:** dort, wo zwei Flächen an einem Knick aufeinandertreffen, oder der offene Rand eines Flächenkörpers. Die Linien zwischen den Dreiecken innerhalb einer Fläche oder rund um eine glatte Wand sind niemals wählbar.
- **Ein Punkt ist eine Ecke**, an der Modellkanten aufeinandertreffen, oder das Ende einer offenen Kante. Ein Eckpunkt innerhalb einer Fläche oder entlang einer runden Kante ist kein Punkt.
- **Nur was Sie sehen können.** Ein Klick wählt die vorderste Fläche, und eine Kante oder Ecke nur, wenn sie dort sichtbar ist. Nichts hinter dem Bauteil wird durch dieses hindurch ausgewählt; drehen Sie die Ansicht, um es zu erreichen.
- **Nur was die Seite verlangt.** In der Nähe eines Features hat eine Ecke Vorrang vor einer Kante und eine Kante Vorrang vor einer Fläche, aber nur unter den Arten, die die Seite annimmt: Eine Ebene wird über eine Fläche ausgewählt und rastet daher nie auf einer Kante ein.

Der Kantenmodus wählt die Fläche zwischen den Kanten, wenn sich keine Kante unter dem Mauszeiger befindet; Alt+Klick (Option+Klick unter macOS) wählt ein einzelnes Kantensegment statt der ganzen Kette. Dieselbe Regel gilt für die Auswahl, die ein KI-Agent über MCP anhand der Feature-ID trifft: Eine ID, die ein Klick nicht hätte auswählen können, wird unter Nennung dieser ID abgelehnt.

## Reihenfolge

Der Postprozessor gibt die Arbeitsgänge in der Reihenfolge aus, in der der Browser sie auflistet. Welche Reihenfolge zu wählen ist und warum, wird unter [Reihenfolge der Arbeitsgänge](@/guide/check-and-post/order-of-operations.md) behandelt.

## Schnittrezepte

Ein Schnittrezept bewahrt die Einstellungen eines Arbeitsgangs, der gut geschnitten hat, damit Sie sie auf anderer Geometrie erneut verwenden können. Es enthält die Art des Arbeitsgangs, sein Werkzeug, jeden Parameter (Tiefen, Schnitttiefe, Vorschübe, Stege, Anfahrwege und Abfahrwege, Rampen) und den geltenden Werkstoff des Werkstücks. Rezepte werden in Ihrer eigenen Rezeptbibliothek gespeichert, nicht im Dokument.

- **Save:** Klicken Sie im Browser mit der rechten Maustaste auf einen Arbeitsgang und wählen Sie **Save as Cut Recipe**. Geben Sie einen **Recipe name** ein und klicken Sie auf **Save**. Bei einem Namen, der bereits in der Bibliothek vorhanden ist, wird nachgefragt, bevor dieses Rezept ersetzt wird.
- **Apply:** Klicken Sie mit der rechten Maustaste auf die Zeile **Operations** und wählen Sie **Apply Cut Recipe…**. Wählen Sie ein Rezept und klicken Sie dann auf **Apply to Current Pick**, um den Arbeitsgang auf dem Modell oder der Geometrie hinzuzufügen, die Sie vor dem Öffnen der Liste ausgewählt haben, oder auf **Apply to Stock**. Der neue Arbeitsgang ist ein einziger Rückgängig-Schritt und wird erst erzeugt, wenn Sie ihn erzeugen.

Ein Rezept wird unter Nennung seines Namens abgelehnt, wenn sein Werkzeug nicht mehr im Dokument vorhanden ist oder wenn sein Werkstoff nicht der geltende Werkstoff ist; außerdem gilt jede Prüfung eines neuen Arbeitsgangs. Über MCP tun `save_cut_recipe`, `list_cut_recipes` und `apply_cut_recipe` dasselbe. Im geöffneten Fenster wartet `save_cut_recipe`, `rename_cut_recipe` oder `delete_cut_recipe` eines Agenten darauf, dass Sie das Schreiben der Datei erlauben.

Dieses Rezept ist nicht dasselbe wie die Schnittdaten eines Wasserstrahl- oder Laserwerkzeugs (je Werkstoff und Dicke) auf der Seite [Maschinen](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Erzeugen

{{ <icon name="act-generate" /> }} **Generate** berechnet die Werkzeugbahn und prüft sie. Ein Arbeitsgang kann sich in einem von drei Zuständen befinden (angezeigt durch sein Symbol im Browser):

- {{ <icon name="badge-never" /> }} **Never generated:** Die Werkzeugbahn wurde noch nie erzeugt.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** Etwas, wovon der Arbeitsgang abhängt (das Modell, das Rohteil, das Werkzeug, der Werkstücknullpunkt oder seine eigenen Einstellungen), hat sich seit dem Erzeugen geändert. Erzeugen Sie ihn erneut.
- {{ <icon name="badge-ok" /> }} **Up to date:** Die zwischengespeicherte Werkzeugbahn passt zu ihren Eingaben.

In der Desktop-App wird eine Werkzeugbahn im Hintergrund generiert. Währenddessen zeigt eine Karte oben in der Mitte des Ansichtsfensters **Erzeugen** mit dem Namen des Arbeitsgangs, "(2 of 5)", wenn weitere Arbeitsgänge darauf warten, an die Reihe zu kommen, die bisherige Laufzeit in Sekunden, einen Fortschrittsbalken und eine Schaltfläche **Cancel generation**. Die Karte verschwindet, wenn die Werkzeugbahn fertig vorliegt, wenn die Generierung abgelehnt wird (der Grund bleibt in der Karte **Issues**) oder wenn Sie abbrechen. Beim Abbrechen bleibt die alte Werkzeugbahn erhalten, und die wartenden Arbeitsgänge werden verworfen.

Das Fenster bleibt währenddessen benutzbar: Sie können die Ansicht drehen, auswählen und bearbeiten. Wenn Sie den Arbeitsgang bearbeiten, rückgängig machen oder löschen, während er generiert wird, wird sein Ergebnis verworfen, und eine Meldung fordert Sie auf, ihn erneut zu generieren, sodass ein altes Ergebnis niemals neuere Einstellungen überschreibt. **Regenerate all stale** verwendet denselben Hintergrundprozess und dieselbe Fortschrittskarte. Der Stapel wird als ein einziger rückgängig machbarer Schritt übernommen. **Cancel generation** stoppt den Stapel, ohne die alten Werkzeugbahnen zu ersetzen. Ein einzelnes Generate, das Sie währenddessen starten, wartet, bis der Stapel beendet ist.

Wenn CamCraft für einen Teil eines Arbeitsgangs {{ <icon name="badge-warning" /> }} keine sichere Werkzeugbahn berechnen kann, liefert es Ihnen keine unvollständige oder geratene: Die Generierung bricht mit einer Meldung ab, die die verantwortliche Einstellung oder Geometrie nennt. Bewegungen, die die Prüfungen als unsicher markieren, werden im Ansichtsfenster gekennzeichnet, und eine Meldung, die eine Stelle nennt, kann angeklickt werden, um diese Stelle ins Bild zu holen.

### Zustand Failed, Fortschritt und Abbrechen

Eine abgelehnte Generierung führt zu einem vierten Zustand, **Failed**: Der Arbeitsgang speichert den Grund und die Stelle, zeigt den Grund dort an, wo er den Zustand des Arbeitsgangs anzeigt, und wird nie vom Postprozessor ausgegeben. Unter [Eine Ablehnung lesen](@/guide/reference/refusals.md) steht, wodurch dieser Zustand aufgehoben wird.

Während ein Auftrag läuft, zeigen die Seite des Arbeitsgangs und die Fortschrittskarte, wie weit er ist. Ein 3D-Arbeitsgang zeigt einen Prozentwert an oder "step 7", wenn nur Schritte gezählt werden. Ein 2D-Arbeitsgang zeigt keinen Prozentwert an: Die Karte oben in der Ansicht zeigt den Arbeitsgang, die bisherige Laufzeit in Sekunden und einen leeren Balken, und in der Statuszeile der Seite des Arbeitsgangs steht nur "Generating". Der Balken füllt sich, und ein Prozentwert erscheint, nur dann, wenn der Generator seine Gesamtmenge kennt. Der Prozentwert geht nie zurück, und er zeigt 100 % erst an, wenn die Werkzeugbahn fertig vorliegt.

**Cancel generation** in der Einblendung stoppt den Hintergrundprozess bei seiner nächsten Prüfung. Ein abgebrochener Auftrag schreibt weder eine Werkzeugbahn noch einen Verlaufseintrag, sodass ein Arbeitsgang, der nie generiert wurde, nicht generiert bleibt und eine alte Werkzeugbahn ihren eigenen Status behält, aktuell oder veraltet. Abbrechen löscht auch die in der Warteschlange wartenden Aufträge und einen Durchlauf von Regenerate All. Ein 2D-Generator wird nur an seinen beiden Prüfpunkten gestoppt: Ein Abbruch nach dem zweiten verwirft das Ergebnis, aber die Berechnung kann im Hintergrund zu Ende laufen. Offene Probleme eines Arbeitsgangs, auch eines fehlgeschlagenen, werden auch auf [der Karte Issues](@/guide/getting-started/first-run.md) angezeigt.

<a id="checking"></a>

## Prüfen

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }}, wenn ausgeblendet) zeigt alle zwischengespeicherten Werkzeugbahnen gleichzeitig an.
- {{ <icon name="act-simulate" /> }} **Simulate** spielt das Programm gegen das Rohteil ab. Die Wiedergabekarte unten in der Ansicht hat Zurück, Wiedergabe oder Pause und Vorwärts, eine Zeitleiste mit einem benannten Segment für jeden Arbeitsgang, die Zeit, die Geschwindigkeit und **Stop**, womit die Simulation verlassen wird. Klicken oder ziehen Sie auf der Zeitleiste, um die Abspielposition zu verschieben; klicken Sie auf den Namen eines Arbeitsgangs, um zu dessen Anfang zu springen. Halten Sie die Maus über den Abschnitt eines Arbeitsgangs auf der Zeitleiste, um seinen Namen, seine Zeit sowie seinen Anfang und sein Ende zu lesen. Die Zeiten aller Arbeitsgänge ergeben zusammen die Gesamtzeit. Die Zeitleiste zählt Werkzeugwechsel, Pausen und Wechsel der Aufspannung nicht mit. Dies sind Simulationszeiten: Sie verwenden die Geschwindigkeitswerte der Maschine, und der Eilgang zu einem Arbeitsgang zählt zu diesem Arbeitsgang. Sie weichen von den Schätzwerten in der Werkzeugliste, auf der Seite des Arbeitsgangs, im Aufspannplan und in MCP ab, die die eigene Werkzeugbahn jedes Arbeitsgangs mit einem Eilgang von 100 mm/s zählen und für jeden Werkzeugwechsel 20 s addieren. In einem Fenster, das für die Karte zu niedrig ist, bleiben Pause und Stop in einem kleinen Streifen unten rechts in der Ansicht. **Next op** (Page Down) und **Previous op** (Page Up) halten die Wiedergabe am Anfang eines Arbeitsgangs an, mit dem Rohteil, wie es die vorherigen Arbeitsgänge hinterlassen. Die Anzeige nennt den Arbeitsgang und das schneidende Werkzeug mit seiner T-Nummer. Eine dünne Markierung auf der Zeitleiste zeigt jeden Werkzeugwechsel, und der Tooltip jedes Segments gibt die T-Nummer seines Arbeitsgangs an. Wenn das Fenster für die Bedienelemente der Wiedergabe zu niedrig ist, behält ein kleiner Streifen unten rechts in der Ansicht **Pause** (oder **Play**) und **Stop**, sodass Sie die Wiedergabe immer stoppen können.
- {{ <icon name="tree-stock" /> }} **Deviate** vergleicht das bearbeitete Rohteil mit dem Modell und färbt ein, wo Material stehen geblieben ist oder wo das Programm in das Bauteil geschnitten hat. **Frame rest** und **Frame gouge** führen die Ansicht zur jeweils schlimmsten Stelle.

Die mehrachsigen Arten, Probe, Plasma Profile, Waterjet Profile, Laser Profile und die EDM-Arten (Wire Contour, Sinker Burn, Sinker Side Burn) haben jeweils eine eigene Referenz mit Einstellungen, Standardwerten und häufigen Ablehnungen: [Mehrachsige Arbeitsgänge](@/guide/multi-axis/operations-multiaxis.md), [Antasten](@/guide/operations/operations-probing.md), [Plasmaschneiden](@/guide/operations/operations-plasma.md), [Wasserstrahlschneiden](@/guide/operations/operations-waterjet.md), [Laserschneiden](@/guide/operations/operations-laser.md) und [Draht- und Senkerodieren](@/guide/operations/operations-edm.md).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
