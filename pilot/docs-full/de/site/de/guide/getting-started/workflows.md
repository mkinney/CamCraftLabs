+++
title = "Häufige Arbeitsabläufe"
description = "Anleitungen für typische Aufgaben, vom Planfräsen eines Blocks bis zur erneuten Ausgabe für eine andere Maschine."
weight = 4
aliases = ["guide/workflows/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Kurze Anleitungen, eine pro Aufgabe. Sie sind keine Referenz: Jede verlinkt auf die Seite, die den Bildschirm ausführlich erklärt. Jede Anleitung endet gleich: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, dann {{ <icon name="act-post" /> }} **Post**, das die Ausgabe verweigert und das Betreffende beim Namen nennt, wenn etwas unsicher ist (siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md)). Ein erfolgreicher Lauf des Postprozessors ist keine Garantie; lesen Sie das NC-Programm und machen Sie einen Trockenlauf ([Postprozessor-Ausgabe](@/guide/check-and-post/posting.md)).

Die Anleitungen verwenden ein Beispielbauteil: `testdata/models/Milling-test.step` im Repository, ein kleines STEP-Modell. Mit jedem eigenen STEP-Bauteil funktioniert es genauso.

Alle Anleitungen beginnen gleich: {{ <icon name="folder-open" /> }} **Model**, um das Bauteil zu importieren, {{ <icon name="tree-stock" /> }} **Stock**, um den Block zu beschreiben, {{ <icon name="tree-wcs" /> }} **Origin**, um den Werkstücknullpunkt zu setzen, {{ <icon name="tools" /> }} **Tools** > **New tool…**, um die Fräser anzulegen ([Erster Durchlauf](@/guide/getting-started/first-run.md)).

## Die Oberseite des Rohteils planfräsen

1. Wählen Sie auf der Seite **Stock** die Option Box und verwenden Sie **Fit to Models**, damit der Block das Bauteil abdeckt. Fit to Models übernimmt zuerst Achse, Form, Lage und Drehung des Rohteils, die Sie auf der Seite als Entwurf eingegeben haben, sodass Sie vorher nicht auf Apply klicken müssen. Jede Fläche der Box hat ihr eigenes Aufmaß: Geben Sie der Oberseite das zusätzliche Material, das Sie beim Planfräsen abtragen möchten.
2. Legen Sie unter **Tools** > **New tool…** einen Schaftfräser oder einen Fräser zum Planfräsen an, der größer ist als die gewünschte Breite eines Durchgangs.
3. Fügen Sie **Face** auf der Registerkarte **2D** hinzu. Der Schnitt geht von der Oberseite des Rohteils bis zur Oberseite des Bauteils, in Schritten von 0.5 mm. Um dies zu ändern, verwenden Sie **Cut Z** und unter **Levels** die Einstellung **Stepdown** auf **Heights**. Stellen Sie auf **Passes** den Wert **Stepover (Y spacing)** ein.
4. Klicken Sie auf **Generate** und dann auf **Simulate**: Das Werkzeug muss die gesamte Oberseite des Rohteils abtragen. **Deviate** zeigt verbliebenes Material.

Mehr: [Arbeitsgänge](@/guide/operations/_index.md).

## Die Seiten eines Blocks in zwei Aufspannungen senkrecht zueinander bearbeiten

1. Richten Sie die erste Seite wie oben ein: **Face**, dann **Contour** außen herum, wobei Sie so viel Rohteil stehen lassen, wie Sie für den letzten Durchgang behalten möchten.
2. Setup > **Setups** > **New setup**, mit aktiviertem **Carry stock and WCS over**. Die neue Aufspannung beginnt mit einer Kopie des Rohteils und des Werkstücknullpunkts der ersten.
3. Setzen Sie Rohteil und Werkstücknullpunkt neu, sodass sie den gewendeten Block beschreiben (die Seite Settings der Aufspannung enthält die Ausrichtung, einschließlich Wendungen wie **Flip over X**).
4. Stellen Sie auf der Seite Settings der neuen Aufspannung als Rohteilquelle das ein, was die erste Aufspannung übrig lässt, damit die Prüfung den plangefrästen und profilierten Block sieht.
5. Fügen Sie **Face** bis zur Enddicke hinzu. **Generate**, **Simulate**.
6. **Post** schreibt das Programm für jede Aufspannung. CamCraft lehnt ein übernommenes Rohteil ab, das es nicht prüfen kann, etwa zwischen Aufspannungen auf verschiedenen Maschinen.

Mehr: [Aufspannungen](@/guide/set-up/setups.md).

## Tasche und Kontur an einem 2D-Bauteil fräsen

1. Importieren Sie das STEP-Modell und legen Sie das Rohteil wie oben fest.
2. Fügen Sie **Pocket** auf der Registerkarte **2D** hinzu. Wählen Sie auf **Geometry** die Bodenfläche der Tasche oder deren Kantenschleife im Ansichtsfenster (ein Klick wählt die ganze Fläche).
3. Setzen Sie auf **Heights** den Wert **Bottom Z** auf die Bodenfläche der Tasche und stellen Sie **Stepdown** unter **Levels** ein. Stellen Sie auf **Passes** die Werte **Stepover** und **Stock to leave** so ein, dass das Schruppen Material für einen Durchgang zum Schlichten stehen lässt.
4. Klicken Sie auf **Generate**. Fügen Sie für den Durchgang zum Schlichten eine zweite **Pocket** oder eine **Contour** auf derselben Geometrie mit **Stock to leave** auf null hinzu, und auf dieselbe Weise **Contour** außen herum. Zum Schlichten der Wand mit nur einem Werkzeug können Sie auch **Finish in this operation** in **2D Contour** aktivieren (**Passes** -> **Finish allowance**, **Finishing passes** und **Spring passes**), statt einen zweiten Arbeitsgang hinzuzufügen; verwenden Sie getrennte Arbeitsgänge zum Schruppen und Schlichten immer dann, wenn Sie ein anderes Werkzeug, eine andere Strategie zum Eintauchen oder einen separaten Durchgang zum Schlichten mit **Pocket** benötigen.
5. **Simulate** und **Deviate**; die Schaltflächen **Frame gouge** und **Frame rest** richten die Ansicht auf die schlechtesten Stellen.

## Ein Lochmuster mit Bohrer und Gewindebohrer bearbeiten

1. Fügen Sie **Drill** auf der Registerkarte **Drill** hinzu. Klicken Sie auf **Detect holes**, um die Löcher im Modell zu finden, oder wählen Sie die Löcher selbst aus: Klicken Sie auf der Registerkarte Geometry auf **Pick holes**, klicken Sie dann in der Ansicht auf die Wand oder die runde Kante eines Lochs, um es hinzuzufügen, und klicken Sie auf ein aufgelistetes Loch, um es zu entfernen. Jede Auswahl ist ein Rückgängig-Schritt. Die Klicks funktionieren im Standard-Auswahlmodus Models, und der zweite Klick eines Doppelklicks entfernt das Loch nicht wieder. Klicken Sie auf **Stop picking holes**, wenn Sie fertig sind. Bore und Thread haben dieselbe Schaltfläche; über MCP bewirken `add_picked_hole` und `remove_picked_hole` dasselbe.
2. Wählen Sie den Bearbeitungszyklus (**Cycle**): Anbohren, Bohren, Bohren mit Entspanen, Tiefbohren oder Gewindebohren. Stellen Sie beim Bohren mit Entspanen **Peck depth** ein.
3. Fügen Sie einen Arbeitsgang pro Werkzeug hinzu: zuerst einen NC-Anbohrer, dann den Bohrer, dann einen Gewindebohrer (oder, um mit einem Gewindefräser zu arbeiten, einen Arbeitsgang **Thread** auf der Registerkarte **2D**).
4. **Generate** für jeden, **Simulate** und **Post**. Synchrongewindebohren erfordert eine Maschine, die angibt, es zu unterstützen; eine Maschine ohne diese Unterstützung wird abgelehnt, und die Meldung nennt sie beim Namen.

## Kanten anfasen und entgraten

1. Fügen Sie **Chamfer** auf der Registerkarte **2D** für die Kanten hinzu, die Sie auswählen, oder **Deburr** auf der Registerkarte **3D**, um alle Kanten zu brechen.
2. Verwenden Sie ein Fasenwerkzeug oder einen kleinen Kugelfräser; stellen Sie dessen Größe unter **Tools** ein.
3. **Generate**, dann **Deviate**, um die Kantenbrechung mit dem Modell zu vergleichen.

## Eine Fläche in 3D schruppen und schlichten

1. Fügen Sie **Adaptive** auf der Registerkarte **2D** oder eine 3D-Strategie zum Schruppen unter **3D Pocket** hinzu, mit **Stock to leave** auf **Passes** für das Schlichten.
2. Fügen Sie **3D Finish** hinzu und wählen Sie eine Strategie (parallel, scallop, waterline, pencil und andere). Verwenden Sie einen Kugelfräser.
3. Für die Restmaterialbearbeitung verwenden Sie beim Arbeitsgang zum Schruppen die Einstellung **Rest roughing**, damit er das bearbeitet, was der frühere Arbeitsgang übrig gelassen hat.
4. **Generate** für jeden, **Simulate**, **Deviate**: Suchen Sie zuerst nach Konturverletzungen, danach nach Restmaterial.

## Ein einfaches Bauteil auf der Drehmaschine drehen

1. Klicken Sie auf die Schaltfläche für den Maschinenmodus neben den Registerkarten des Menübands und wählen Sie **Turning**. Das Menüband enthält nun die Registerkarte **Turn**.
2. Legen Sie das Rohteil als Zylinder fest und den Werkstücknullpunkt am Spannfutter oder an der Stirnfläche.
3. Fügen Sie **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** und **Part** in dieser Reihenfolge hinzu, jeweils mit eigenem Werkzeug.
4. **Generate** für jeden in der Reihenfolge, **Simulate**, dann **Post** mit dem Postprozessor Fanuc Lathe.

## Ein Blechteil schneiden

Auf einer Portalfräse (Router): Folgen Sie der vollständigen Schritt-für-Schritt-Anleitung in [Ihr erstes Bauteil auf der Portalfräse](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, Ecke `G54`, `Drill`, `2D Pocket` und `2D Contour` mit Haltestegen — **Tab count**, **Tab width** und **Tab height** unter **Passes** — sowie Hinweise zur Werkstatt-Portalfräse mit RichAuto DSP A11).

An einer Plasmaanlage mit Maschinentisch: Klicken Sie auf die Schaltfläche für den Maschinenmodus und wählen Sie **Plasma cutting**, fügen Sie **Plasma Profile** hinzu und stellen Sie auf dessen Seite **Compensation** und **Direction** ein. Legen Sie das Brennerwerkzeug mit **Kerf width** an; **Pierce height** steht auf der Seite des Arbeitsgangs.

**Simulate** und **Post** wie gewohnt.

## Einen Auftrag für eine andere Maschine erneut ausgeben

1. Öffnen Sie die Seite **Machine** der Aufspannung und verwenden Sie **Load machine (.mch)**, oder wählen Sie eine andere Maschine, und wählen Sie dann deren Postprozessor auf der Seite **Post**.
2. Generieren Sie die veralteten Arbeitsgänge neu (**Regenerate all stale** oder **Generate** bei jedem).
3. **Post**. Lesen Sie, was abgelehnt wird: Eine Ablehnung wegen einer Maschinengrenze nennt die Achse oder Einstellung und den Grenzwert. Korrigieren Sie die Aufspannung, nicht den Grenzwert.

## Die Werkzeugbibliothek verwenden

**Tools** kann eine Bibliothek exportieren (**Export library…**), und **Import library…** liest sie wieder ein, sodass Werkzeuge auftragsübergreifend wiederverwendet werden.

## Eine Anordnung der Bereiche speichern

Öffnen Sie **View > Panels > Panel setups...**, nachdem Sie die Bereiche angeordnet haben. Geben Sie einen Namen ein und wählen Sie **Save current setup**. Wählen Sie **Load** neben einer gespeicherten Anordnung, um sie wiederherzustellen, oder **Delete**, um sie zu entfernen. **Reset layout** kehrt zur Standardanordnung zurück.

Die gespeicherte Anordnung behält die geöffneten Bereiche, die Größen beim Teilen, die Reihenfolge der Registerkarten, die aktiven Registerkarten, die eingeklappten Bereiche und die Positionen schwebender Fenster.

Sie benötigen keine gespeicherte Einrichtung, damit die Bereiche dort bleiben, wo Sie sie hingelegt haben. Beim Schließen behält CamCraft die Anordnung dieses Moments, und der nächste Start öffnet damit: Ein Bereich Properties, den Sie nach links unter den Browser verschoben haben, ist noch dort. **Open with the panels as they were at the last close** ist standardmäßig eingeschaltet. Schalten Sie es aus, um mit dem Standardlayout zu starten. Ein Zurücksetzen (**Reset layout** oder **Reset to default** in diesem Fenster) vor dem Schließen ergibt beim nächsten Start das Standardlayout. Wenn die Anordnung vom letzten Schließen nicht gelesen werden kann, wird die zuletzt gespeicherte oder geladene Einrichtung verwendet, sonst das Standardlayout, und die Statuszeile nennt den Grund.

Einrichtungen der Bereiche sind Anwendungseinstellungen in `panel-setups.json`, getrennt vom Projekt. Das Laden einer Anordnung ändert den Zustand der Ansicht und wird nicht in den Rückgängig-Verlauf aufgenommen.

## Noch nicht

Der Import einer Werkzeugbibliothek aus einem anderen System und ein Maschinenmodus für Portalfräsen (Stege funktionieren heute bei einer Kontur auf der Fräsmaschine) werden hier nicht beschrieben, weil sie noch nicht auf `main` sind.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
