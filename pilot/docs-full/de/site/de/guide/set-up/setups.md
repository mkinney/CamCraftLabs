+++
title = "Aufspannungen"
description = "Rohteil, Werkstücknullpunkte, Maschinen, Postprozessoren und Spannvorrichtungen je Aufspannung."
weight = 1
aliases = ["guide/setups/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Eine Aufspannung enthält das Rohteil, den Werkstücknullpunkt, die Maschine, den Postprozessor, die Spannvorrichtungen und die Werkzeuge für eine Einspannung. **Create first setup** (Setup > Setups) macht aus dem Rohteil und dem Werkstücknullpunkt des Dokuments eine ausdrückliche Aufspannung. **New setup** fügt eine weitere hinzu. Eine leere Aufspannung ohne geerbte Maschine verwendet die Maschine, die in der Machines Library mit **Set as default** festgelegt ist. Fehlgeschlagene und unterdrückte Arbeitsgänge zählen mit. **Issues** erklärt übersprungene oder abgelehnte Standardvorgaben, solange die Aufspannung im geöffneten Projekt ist und keine Maschine hat.

## Die Aufspannung im Browser

Jede Aufspannung erscheint im Browser. Klicken Sie auf die eigene Zeile der Aufspannung {{ <icon name="tree-setup" /> }}, um ihre Seite **Settings** zu öffnen: ob sie die aktive Aufspannung ist, woher ihr Rohteil stammt, wie das Bauteil ausgerichtet ist und welche Bezeichnung des Werkstückkoordinatensystems der Postprozessor schreibt. Darunter stehen die Zeilen der Aufspannung:

- {{ <icon name="tree-wcs" /> }} **WCS:** der Werkstücknullpunkt der Aufspannung.
- {{ <icon name="tree-stock" /> }} **Stock:** das Rohteil der Aufspannung.
- {{ <icon name="tree-op-group" /> }} **Operations:** die Arbeitsgänge der Aufspannung.
- {{ <icon name="tree-machine" /> }} **Machine:** die Maschine der Aufspannung. Sie kann der Maschine des Dokuments folgen oder eine eigene haben. **Load machine (.mch)** lädt eine Maschinendatei. Im Browser bleibt eine Maschinen- oder Postprozessordatei, die Sie laden, für die Dauer der Sitzung erhalten und ist in den Listen mit **(this session)** gekennzeichnet. Das Laden einer Datei, deren Maschinenname bereits vergeben ist und deren Text abweicht, wird abgelehnt, und das Original bleibt verfügbar. Eine einzelne Maschinen- oder Postprozessordatei über 32 MiB wird abgelehnt, bevor der Browser sie liest. Bei einer Maschine, die das Werkstück auf einem Drehtisch dreht, gibt diese Seite auch den Ursprung des Werkstückkoordinatensystems der Aufspannung vom Drehpunkt des Drehtischs aus an, den der Postprozessor benötigt: siehe [Ausschwenken beim Teilen](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** der Postprozessor, mit dem die Aufspannung ausgibt: ein integrierter Postprozessor oder **Load post (.cps)** für ein eigenes Skript.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** Maschinenschraubstöcke, Spannpratzen und andere Spannmittel, importiert oder aus der Vorrichtungsbibliothek platziert. Siehe [Spannmittel und Vorrichtungen](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** die Werkzeuge, die die Arbeitsgänge dieser Aufspannung verwenden, in der Reihenfolge der Werkzeugwechsel.

![Übersicht einer Aufspannung in CamCraft mit Browserbaum, Bauteil, Rohteilumriss, Werkstücknullpunkt und erzeugten 2D-Werkzeugbahnen](../../../images/guide/setup-overview.png)

## Gruppen im Browser

Modelle lassen sich im Browser in dauerhaften **Modellgruppen** organisieren. Eine Gruppe hat einen festen Schlüssel (`ModelGroup1`, `ModelGroup2`, ...), der sich nie ändert, und eine Anzeigebezeichnung, die Sie umbenennen können. Ein Modell gehört höchstens zu einer Gruppe, und eine Gruppe enthält keine Geometrie: Sie ist nie die Quelle eines Arbeitsgangs und ändert weder Rohteil noch Simulation noch die Postprozessor-Ausgabe.

Klicken Sie mit der rechten Maustaste auf ein Modell und wählen Sie unter **Group** den Eintrag **Add to group…** (er bietet **New model group…** und die vorhandenen Gruppen an), **Move to group…** oder **Remove from group**. Klicken Sie mit der rechten Maustaste auf eine Gruppenzeile für **Rename**, **Add models…**, **Hide group** oder **Show group** sowie **Delete group (keep models)**. Eine Gruppenzeile öffnet die Seite Model Group; sie wählt die Gruppe aus, nicht ihre Mitglieder. Ein Aufklappschalter in der Zeile blendet die Mitglieder ein oder aus. **Hide group** blendet die Mitglieder in der Ansicht zusätzlich zum eigenen Augensymbol jedes Modells aus, sodass ein Modell, das Sie ausgeblendet hatten, ausgeblendet bleibt, wenn die Gruppe wieder eingeblendet wird. Beim Löschen einer Gruppe bleiben ihre Modelle erhalten, und wird das Löschen eines Modells rückgängig gemacht, steht es wieder an seinem Platz in seiner Gruppe.

Gruppen werden in der Projektdatei gespeichert, und eine Datei ohne Gruppen bleibt unverändert. Die MCP-Werkzeuge `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` und `remove_model_from_group` tun dasselbe wie der Browser, jedes als ein Rückgängig-Schritt. Gruppentransformationen, Kopien, Muster und verschachtelte Gruppen sind nicht Teil dieses Releases.

<a id="place-a-dxf-profile"></a>

## Ein DXF-Profil platzieren

Eine DXF-Zeichnung ist ein Profil auf dem Rohteil einer Aufspannung, kein Volumenkörper-Modell. Erzeugen Sie zuerst das Rohteil. Öffnen Sie auf der Seite **Stock** den Bereich **DXF profiles** und wählen Sie **Add DXF profile…**. In der Desktop-App können Sie auch eine einzelne `.dxf`-Datei auf das Fenster ziehen, um sie auf das Rohteil der aktiven Aufspannung zu importieren. Das Ablegen ohne Rohteil wird abgelehnt: "make a stock first (Setup > Stock)". Im Browser wird das Ablegen abgelehnt; verwenden Sie für diesen Ablauf die Desktop-App.

Die Automatisierungsbefehle `import_dxf` (MCP) und `cam.importDxf(path, { setup, units, join_tol, name })` (Skript) platzieren es auf der Rohteiloberseite am Rohteilnullpunkt. Bei quaderförmigem und zylindrischem Rohteil ist dieser Nullpunkt der XY-Mittelpunkt. Ein verschobenes oder in der Größe geändertes Rohteil nimmt sein Profil mit.

Jede Profilzeile hat **Profile X**, **Profile Y** und **Profile angle (deg)**. Wählen Sie **Place profile**, um die Platzierung anzuwenden, **Hide profile** oder **Show profile**, um die Sichtbarkeit zu ändern, oder **Delete profile**, um das Profil zu entfernen. Zum Beispiel platzieren X 10 mm, Y 5 mm und Winkel 90 die Zeichnung 10 mm quer und 5 mm längs auf der Rohteilfläche, um eine Vierteldrehung gedreht. Die Entsprechung in der Automatisierung ist `move_dxf_profile`. Das Profil bleibt auf dieser Fläche; es hat keine eigene Z-Bewegung. Import, Platzierung und Löschen lassen sich rückgängig machen; das Ausblenden ist ein Zustand der Ansicht.

Eine Zeichnung ohne Einheiten wartet bei **DXF units** und zeigt ihre Breite und Höhe in beiden Lesarten. Wählen Sie **Millimeters** oder **Inches** entsprechend den für die Zeichnung vorgesehenen Einheiten. **Cancel** platziert nichts; CamCraft errät die Einheiten nie. Die Automatisierung lehnt den Import ab, bis die Einheiten angegeben sind. Lesen Sie in der Importzusammenfassung nach, welche DXF-Elemente übersprungen wurden.

Zwei Zeichnungsfehler kosten nicht mehr den ganzen Umriss. Ein wiederholter Polylinienpunkt (ein Segment der Länge null) wird übersprungen und in der Importzusammenfassung als "zero-length polyline segment" gezählt; früher wurde deswegen die Zeichnung abgelehnt. Eine Linie oder ein Bogen, deren Enden innerhalb der Verbindungstoleranz liegen, wird einzeln abgelehnt, und die Meldung nennt das Element. Die Nachbarn werden nur dort verbunden, wo ihre eigenen Enden innerhalb der Toleranz liegen, sodass der übrige Teil eines geschlossenen Umrisses seine Schleife behält und eine größere Lücke offen bleibt.

**Die Ketten eines Profils bearbeiten.** Jede DXF- oder SVG-Profilzeile auf der Seite Stock hat zwei Aktionen, dieselben rückgängig zu machenden Befehle wie die MCP-Werkzeuge. Haken Sie Ketten an, geben Sie einen Ziellayer ein und wählen Sie **Move chains to layer**: Ein neuer Layername legt den Layer an. **Split into parts** teilt das Profil in je ein Profil pro Teil auf. Eine Ablehnung ("DXF profile chains not moved: ..." oder "DXF profile not split: ...") wird auf der Seite angezeigt und ändert nichts: zum Beispiel ein leerer Layername, keine angehakte Kette oder ein Profil aus nur einem Teil.

Der DXF-Import löst Blöcke auf. Jedes INSERT platziert die Linien, Bögen, Kreise, Splines und Ellipsen seines Blocks. Die Platzierung kann den Block verschieben, drehen, skalieren und spiegeln und ihn in Zeilen und Spalten wiederholen. Verschachtelte Blöcke werden bis zu 8 Ebenen gelesen. Ungleiche Maßstäbe sowie Splines und Ellipsen in jeder platzierten Größe werden zu tangentialen Bögen innerhalb von 1 µm. Ein Block, der sich selbst enthält, ein fehlender Block und zu viele Kopien werden abgelehnt, und die Meldung nennt sie. Eine beschädigte Datei, die ein MPOLYGON oder einen 3D-Flächendatensatz in einem Abschnitt ohne Geometrie verbirgt, wird abgelehnt und nicht ohne diesen Datensatz gelesen.

**Unterstützte Arbeitsgänge:** 2D-Kontur, 2D-Anfasen, Trace und Gravieren können aus einem ganzen Profil oder aus ausgewählten Ketten oder Layern erzeugt werden. Anfasen erfordert geschlossene Ketten. 2D-Tasche, 2D Adaptive und 2D-Versatz erfordern ausgewählte geschlossene Ketten oder Layer und lehnen ein ganzes Profil als Quelle ab. Nut und Trochoidale Nut erfordern eine ausgewählte Kette; Drahtkontur erfordert eine ausgewählte geschlossene Kette. Jede Art behält ihre eigenen Prüfungen für Werkzeug, Rohteil und Geometrie. Andere Arten lehnen die Erzeugung aus einem Profil ab, und die Meldung nennt die Art. Die übrigen Grenzen beim Fräsen finden Sie unter [DXF-Profile](@/guide/operations/operations-2d.md#dxf-profiles). Ein 3D-Arbeitsgang benötigt ein Volumenkörper-Modell. Höhen mit Bezug auf Modelloberseite und Modellunterseite haben bei einem Profil keinen Wert; verwenden Sie Rohteilbezüge oder feste Bezüge.

**Inkompatible Dateiänderung:** Profile erfordern die Projektformatversion 71 oder höher. Ein Build, der nur Version 70 oder älter liest, lehnt eine neuere Datei ab, statt die Aufspannung ohne ihre Profile zu öffnen. Bewahren Sie eine ältere Kopie auf, falls Sie zu einem älteren Build zurückkehren müssen.

## Eingegebener Text als Umrissformen

Umrisstext erzeugt geschlossene Buchstabenformen in einer **TrueType**-Schrift. Er unterscheidet sich von den einlinigen Strichen, die zum Gravieren von Text verwendet werden. Die innere Schleife eines Buchstabens, etwa das Loch im O, bleibt ein Loch. Die Formen werden im Projekt als Profil auf der Rohteiloberseite der Aufspannung gespeichert; die Schrift wird nicht benötigt, um dieses Profil erneut zu öffnen.

Einen Desktop-Dialog für Umrissschriften oder eine Schriftauswahl gibt es noch nicht. Erzeugen Sie zuerst das Rohteil und rufen Sie dann mit einem [MCP-Agenten](@/guide/automate/mcp.md), der mit der App verbunden ist, `insert_outline_text` auf. Zum Beispiel platzieren die folgenden Werkzeugargumente das linke Ende der Grundlinie vom Nullpunkt der Rohteiloberseite aus 10 mm quer und 5 mm längs. Ersetzen Sie den Schriftpfad durch eine Datei auf dem Computer, auf dem CamCraft läuft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` ist die Versalhöhe der Schrift in mm, von 0.5 bis 1000. `angle` dreht die Grundlinie, von oben gesehen, in Grad gegen den Uhrzeigersinn. `letter_spacing` fügt zwischen den Buchstaben einen Abstand in mm hinzu. Verwenden Sie eine `.ttf`-Datei oder eine `.otf`-Datei mit TrueType-Umrissen. CFF-Umrisse, Schriftsammlungen, fehlende Zeichen, sich kreuzende oder berührende Umrisse und leerer Text werden abgelehnt, und die Meldung nennt das Problem. Die Aufspannung muss ein Rohteil haben.

Das Ergebnis erscheint bei den anderen **DXF profiles** auf der Seite Stock. Verschieben Sie es mit **Profile X**, **Profile Y**, **Profile angle (deg)** und **Place profile** wie oben beschrieben. Das Einfügen ist ein Rückgängig-Schritt. Beim Speichern des Projekts bleiben die geschlossenen Formen erhalten. Die oben genannten unterstützten Profil-Arbeitsgänge und ihre Grenzen gelten auch für Umrisstext, einschließlich der Überlappungsregel für abgetastete Bereiche beim 2D-Anfasen. Zum Beispiel kann 2D-Kontur einem Buchstabenumriss folgen, oder 2D-Anfasen kann dessen geschlossenen Rand anfasen; keiner der beiden Arbeitsgänge behandelt den Umriss als massives Volumenkörper-Teil oder erlaubt einen Schnitt in ein zu erhaltendes Teil. Ein Arbeitsgang 2D-Tasche, Adaptive oder Versatz räumt die ausgewählten geschlossenen Ketten der Buchstaben aus. Die innere Schleife eines Buchstabens (zum Beispiel im "O") ist nur dann eine Insel, wenn sie ebenfalls ausgewählt ist.

## Eingegebener Text zum Gravieren

Geben Sie den Text auf der Seite des Arbeitsgangs Engrave ein: siehe [Gravieren: Eingegebener Text](../../operations/operations-2d/#typed-text). Auf der Seite **Stock** öffnet **Add text…** in der Gruppe der Profile dasselbe Formular. **Insert text** erzeugt ein Profil, das sich rückgängig machen lässt; wählen Sie es als **Source** eines Arbeitsgangs zum Gravieren. Das Bedienelement ist deaktiviert, solange die Aufspannung kein Rohteil hat, und ein abgelehnter Text bleibt zum Korrigieren im Formular. Das Öffnen oder Anlegen eines anderen Projekts löscht den Textentwurf.

## Verknüpfte Modelle

Ein Modellimport aus einer Datei in der Desktop-App speichert eine Verknüpfung zu dieser Quelldatei. Wenn sich die Datei ändert, importiert CamCraft sie erneut über den normalen Importbefehl. Dabei bleibt die Identität des Modells erhalten, und abhängige Werkzeugbahnen werden als veraltet markiert. Erzeugen Sie nach einer Änderung der Quelle den Job neu und prüfen Sie ihn. Standardmäßig wird nichts automatisch erzeugt oder mit dem Postprozessor ausgegeben. Der Import ist ein Rückgängig-Schritt. Rückgängig behält das alte Modell, bis sich die Datei erneut ändert. Bei einer fehlenden oder nicht lesbaren Datei bleibt das Modell erhalten, und die Statuszeile meldet das Problem.

Damit die Werkzeugbahnen ohne Klick folgen, aktivieren Sie **Regenerate toolpaths when a linked model changes** auf der Seite **Tools and import** der **Settings**. Die Option ist standardmäßig ausgeschaltet. Wenn sie eingeschaltet ist, wartet CamCraft, bis sich die Datei etwa eine Sekunde lang nicht geändert hat, importiert sie erneut und generiert dann die Arbeitsgänge neu, die durch die Änderung Stale geworden sind, so wie **Regenerate all stale** es tut. Ein Arbeitsgang, der schon vor der Änderung Stale war, bleibt Ihnen überlassen. Ein Arbeitsgang, der nicht neu generiert werden kann, behält seine alte Werkzeugbahn, bleibt Stale und wird in der Statuszeile genannt. Es wird nichts per Postprozessor ausgegeben oder gespeichert. Die Neugenerierung ist nach dem Import ein eigener Rückgängig-Schritt. Wenn sich die Datei während einer laufenden Neugenerierung ändert, lässt CamCraft diese zu Ende laufen, importiert dann die Datei und generiert erneut.

Ein Modell aus einer SolidCraft-Datei `.sc` behält bei einem solchen erneuten Import seine Auswahlen, soweit möglich. Die Auswahl einer Fläche oder eines Patches folgt der Fläche mit demselben SolidCraft-Namen, und die Auswahl einer Kantenkette folgt der Kette, die zwischen denselben benannten Flächen auf jeder Seite verläuft. Eine Auswahl folgt nur, wenn die Namen keinen Zweifel lassen. Eine Auswahl, die nicht folgen kann, bleibt wie sie war, der Bericht zum erneuten Import nennt sie (eine Kante zum Beispiel als `edge 'F2:bottom | F2:side:a'`), der Arbeitsgang wird als prüfbedürftig angezeigt, und die Generierung lehnt die verlorene Auswahl weiterhin ab und nennt sie dabei.

**Save As** in einen anderen Ordner lässt jede relative Verknüpfung auf dieselbe Datei zeigen. Vor dem Speichern schreibt CamCraft jede relative Verknüpfung neu, relativ zum neuen Ordner (`parts/x.stl`, aus `old/` nach `new/` gespeichert, wird zu `../old/parts/x.stl`), als einen Rückgängig-Schritt, der nur dann in den Verlauf eingeht, wenn das Speichern gelingt. Ein fehlgeschlagenes Speichern stellt die Verknüpfungen wieder her. Absolute Verknüpfungen bleiben unverändert; auch beim Speichern in denselben Ordner und beim ersten Speichern eines Projekts, das noch nie gespeichert wurde, werden keine Verknüpfungen geändert. Eine Verknüpfung, die nicht relativ geschrieben werden kann (eine Datei auf einem anderen Laufwerk oder ein Ordner, der nicht gelesen werden kann), wird zum absoluten Pfad. Das Fenster, das Skript `cam.save` und das MCP-Werkzeug `save_project` tun dies alle, und die Statuszeile meldet, wie viele Verknüpfungen neu geschrieben wurden.

Um Aktualisierungen zu beenden, klicken Sie im Browser mit der rechten Maustaste auf das Modell und wählen Sie **Unlink from**, gefolgt vom Dateinamen. Rückgängig stellt die Verknüpfung wieder her. MCP `set_model_link` kann auf einen anderen Pfad verknüpfen oder die Verknüpfung entfernen. Eine verschobene Quelldatei benötigt eine neue Verknüpfung; im Fenster gibt es noch kein Bedienelement Link to file. Siehe [Öffnen einer Datei über die Befehlszeile](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Werkstücknullpunkt

Jede Aufspannung besitzt ein eigenes Werkstückkoordinatensystem {{ <icon name="tree-wcs" /> }}. G54 bis G59 ist nur die Bezeichnung, die der Postprozessor dafür schreibt. Höhen, die vom Werkstücknullpunkt aus gemessen werden, verwenden die Nullpunktverschiebung der Aufspannung.

Auf der Seite für das Werkstückkoordinatensystem (WCS) akzeptiert **Pick markers in viewport** die Quadermarker, die Bauteilecken und die Mittelpunkte runder Kanten. Bei Überlappung von Punkten hat ein Quadermarker Vorrang. Ein Klick auf eine Bauteilecke setzt den Nullpunkt dorthin; eine runde Kante liefert ihren Mittelpunkt.

Bei einer Aufspannung zum Fräsen deaktiviert die Seite für das Werkstückkoordinatensystem (WCS) **Tilt about X (roll)**, **Tilt about Y (pitch)** und die Schaltflächen **Turn X+**, **Turn X-**, **Turn Y+** und **Turn Y-**, weil beim Fräsen der Schnitt entlang der Maschinenachse Z erfolgt und die Generierung einen von Z weggeschwenkten Werkstücknullpunkt ablehnt. Ein Hinweis verweist auf **Part alignment** auf der Seite Setup, das stattdessen das Bauteil dreht. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** und **Level** bleiben aktiv. Ein eingegebener Wert gilt, sobald Sie sein Feld verlassen, als ein Rückgängig-Schritt. Auf einer Drehmaschine bleiben die Felder zum Schwenken und alle sechs Schaltflächen zum Drehen aktiv. Wenn ein vorhandener Werkstücknullpunkt zum Fräsen bereits geschwenkt ist, warnt die Seite, dass die Generierung ihn ablehnen wird: Klicken Sie auf **Level** und drehen Sie dann das Bauteil mit Part alignment.

Die Bedienelemente zur Ausrichtung der Aufspannung können ein Bauteil anhand von Flächen, Achsen, drei Punkten oder einer Zylinderwand ausrichten. Für einen Zylinder wählen Sie **Pick wall**, wählen dessen gekrümmte Wand aus, wählen die Zielachse und optional einen Winkel oder eine Umkehrung und wählen dann **Apply cylinder**. **Place origin** kann einen Rohteilquader, einen Modellquader oder einen ausgewählten Eckpunkt verwenden und behält dabei die Drehung des Werkstückkoordinatensystems (WCS) bei. Diese Änderungen können rückgängig gemacht werden. MCP stellt dieselben Befehle für Zylinder und Nullpunkt bereit.

Wenn eine Achse des Werkstücknullpunkts umgekehrt ist, zeigt die Seite für das Werkstückkoordinatensystem (WCS) die Ablehnung des Postprozessors für diese Umkehrung an, wenn der Postprozessor sie ablehnt. Die Seite meldet nur dann, dass das Programm gespiegelt wird, wenn der Postprozessor die Umkehrung zulässt. Ist keine Achse umgekehrt, zeigt die Seite keinen Hinweis zur Umkehrung.

Planfräsen, Kontur, Tasche und 2D Adaptive können in einer ausgerichteten Aufspannung zum Fräsen ausgewählte Features generieren. **3D Pocket**, **3D Adaptive** und **3D Finish** funktionieren dort ebenfalls, einschließlich der Bereichseinstellungen und ausgewählter Begrenzungen im Koordinatensystem der Aufspannung. Zusätzliche Bereichseinstellungen bei den 2D-Arten, Schwenken in Kombination mit Auswahlen und nicht verifizierte Arten von Arbeitsgängen erhalten weiterhin Ablehnungen, die den Grund benennen. Behalten Sie jede Auswahl bei der dafür vorgesehenen Aufspannung; eine Änderung der Ausrichtung macht die betroffenen Werkzeugbahnen Stale.

<a id="carrying-stock-to-the-next-setup"></a>

## Rohteil in die nächste Aufspannung übernehmen

**New setup** mit aktiviertem **Carry stock and WCS over** beginnt die neue Aufspannung mit einer Kopie des Rohteils und der Lage des Werkstücknullpunkts der aktiven Aufspannung; platzieren Sie die Kopie neu, um zu beschreiben, wie das Bauteil umgespannt wird.

Die Kopie wird einmal erstellt. Wird das Rohteil der ersten Aufspannung später vergrößert und verwendet die neue Aufspannung noch ihre eigene, unbearbeitete Kopie, wird der Postprozessor angehalten: Die Meldung nennt beide Aufspannungen und wie weit das größere Rohteil über die Kopie hinausragt. Legen Sie das Rohteil der neuen Aufspannung erneut fest, oder lassen Sie sie übernehmen, was die vorhergehende Aufspannung übrig lässt. Die Kopie einer Kopie wird mit dem ersten Rohteil verglichen, von dem sie stammt. Ein Rohteil, das Sie selbst festlegen, wird nicht verglichen.

Auf der Seite Settings jeder Aufspannung nach der ersten kann die Rohteilquelle stattdessen das sein, was die vorhergehende Aufspannung übrig lässt. Die Verifikation, die Restmaterialbearbeitung und die Prüfungen der Spannvorrichtungen dieser Aufspannung sehen dann das Material, das die frühere Aufspannung übrig gelassen hat, nicht das ursprüngliche Rohteil. CamCraft lehnt diese Auswahl ab und benennt sie dabei, wenn es die Übernahme nicht verifizieren kann, zum Beispiel zwischen Aufspannungen auf verschiedenen Maschinen.

Eine seitliche Aufspannung kann das frühere Rohteil durch jede Drehung um X, Y oder Z übernehmen, nicht nur durch eine Vierteldrehung (90 Grad): Eine Dreh-Schwenktisch-Neigung von 30 Grad und eine schräge Drehung werden ebenfalls übernommen. Abgelehnt, und beim Namen genannt, bleiben eine Übernahme zwischen Aufspannungen auf verschiedenen Maschinen, eine Drehung, die das Bauteil spiegelt, eine Übernahme auf einer Maschine, die keine Fräsmaschine ist, und eine schräge Drehung bei einem Rohteil, das die Feld-Engine hält. Bei einer seitlichen Übernahme behält die Säulensimulation eine konservative Hülle: Sie kann zusätzliches Material stehen lassen, entfernt aber nie Material nur deshalb, weil die Aufspannung gedreht wurde. Lesen Sie den Hinweis zur Übernahme im Prüfbericht.

Wenn der Schnittverlauf zu groß ist, um exakt gelesen zu werden (Säulen mal Schnitte übersteigen zehn Millionen), wie nach einem Schruppen des gesamten Modells, wird eine seitliche Aufspannung als Säulenhülle übernommen und nicht abgelehnt. Die Hülle ist nie kleiner als der Volumenkörper und auf einer gedrehten Fläche höchstens eine Zelle größer, und die Schnitte nach der Drehung gehen in die Säulen ein. Die nächste Aufspannung wird nicht mehr gegen den Rohquader beurteilt, sodass ihre Prüfungen von Werkzeughalter und Schaft noch nicht zerspantes Rohteilmaterial nicht als Bauteil melden. Jede andere Ablehnung des exakten Lesens, etwa bei nicht endlicher Geometrie, führt weiterhin zu einer Ablehnung, die den Grund benennt.

Ein quaderförmiges Rohteil, das seinen Schnittverlauf behält, behält bei einer seitlichen Drehung, ob Vierteldrehung oder nicht, auch die bearbeiteten Wände und Kavitäten, nicht nur die Säulenhöhen. Die Übernahme behält die Geometrie des vom Werkzeug überstrichenen Volumens und liest getrennte Materialintervalle entlang der neuen Säulen, und spätere Schnitte, Rohteilbeschnitte und weitere Drehungen behalten sie bei. Die Prüfungen der Spannvorrichtungen verwenden diese Intervalle, sodass eine Spannvorrichtung eine fertige Wand berühren oder in einer Kavität sitzen kann, ohne dass eine falsche Kollision gemeldet wird. Ein späterer Schnitt durch das Bauteil wird weiterhin erkannt.

Das Prüfergebnis behält eine vor der Drehung geschnittene Konturverletzung bei, auch wenn diese Hülle sie in der neuen Ansicht verdeckt. Bevor es Konturverletzungen beibehält, rechnet es die deklarierten Fasen, Entgratungen und Markierungen der verlassenen Aufspannung an, auch dann, wenn die nächste Aufspannung mit einem neuen Rohquader beginnt. Ein Schnitt, der tiefer ist als diese deklarierte Endbearbeitung (Fase, Entgratung oder Markierung), bleibt eine Konturverletzung; eine spätere Aufspannung kann ihn nicht aufheben.

## Nur Rohteil

Ein aus einem Modell erzeugtes Rohteil kann ein Gussteil oder ein Rohling sein, der bereits im Eingangszustand unterhalb des Bauteils liegt. Aktivieren Sie **The source model is raw stock only (not judged as the part)** auf der Seite Stock, wenn das Quellmodell dieser Rohling ist und das fertige Bauteil ein eigenes Modell ist. Die Konturverletzungsprüfung des Postprozessors beurteilt das Quellmodell dann nicht als Bauteil. Ein Arbeitsgang, der das Quellmodell bearbeitet, beurteilt es wieder. CamCraft nennt eine Markierung namentlich, wenn sie nicht mehr zu ihrem Modell passt.

Bei gesetzter Markierung hält ein Rohteil, das bei seinen Eingangshöhen bereits unterhalb des Bauteils liegt, den Postprozessor weiterhin an, als Konturverletzung. Um dieses Rohteil für die Sitzung zu akzeptieren, bestätigen Sie die geerbten Defizite: Der Postprozessor vergleicht dann auf demselben Simulationsraster das Rohteil, das er erhält, mit dem Rohteil, das das Programm übrig lässt, und meldet als Hinweis die Anzahl der Zellen, die auf ihren Eingangshöhen bleiben, die größte Tiefe und deren Position. Ein neues oder tieferes Defizit hält den Postprozessor weiterhin an. Die Bestätigung ist über MCP verfügbar: `set_raw_stock_only` mit `report_inherited_deficits`. Sie gilt nur für die Sitzung; das Öffnen des Projekts löscht sie und behält die Markierung.

Die Bestätigung hat einen engen Geltungsbereich. Sie meldet die unveränderten Defizite nur für eine einzige aufrechte Aufspannung auf der Säulen-Rohteil-Engine. In folgenden Fällen hebt sie diese nicht auf:

- der Rohteil-Durchlauf erstreckt sich über mehr als eine Aufspannung;
- ein geplanter Arbeitsgang verwendet einen Fräser für Hinterschneidungen;
- das Programm enthält einen Brenner: Der Brenner trägt Material ab, das das Säulen-Rohteil nie erfasst;
- ein Messtaster läuft in einer anderen Aufspannung.

Ein Drahtprogramm liest den Hinweis nie. Die Rohteilsimulation lehnt einen Drahtschnitt in jedem Fall ab und nennt die Drahtgesetze, weil die Drahtgesetze ihn verifizieren.

Ein Programm, das nur aus Messtastern oder Brennern besteht, schneidet nichts, daher beurteilen seine Arbeitsgänge kein Rohteil. Der Rohteil-Durchlauf beurteilt dieses Programm, und der Postprozessor lehnt es unter Nennung seines Namens ab, wenn der Durchlauf sein Rohteil nicht über die Aufspannungen hinweg mitführen kann.

Außerhalb dieses Geltungsbereichs bleibt die vollständige Prüfung auf Konturverletzungen in Kraft.

## Geführtes Einrichten: Neue Aufspannung

Klicken Sie auf der Seite **Setups** (**Setup > Setups**) auf **Guided setup…**, um das Fenster **Geführtes Einrichten: Neue Aufspannung** zu öffnen. Es führt durch vier Schritte (oder zwei, wenn **Set stock and WCS now** ausgeschaltet ist) und erstellt und aktiviert die neue Aufspannung in einem einzigen Rückgängig-Schritt:

1. **Machine**: Wählen Sie die **Machine** und den **Post processor** für diese Aufspannung, ohne die Maschine des Dokuments oder eine andere Aufspannung zu ändern. Die Liste **Post processor** enthält die Postprozessoren, die die gewählte Maschine bedienen, und beginnt mit dem eigenen Postprozessor der Maschinendatei (wenn dies ein integrierter Postprozessor ist, der die Maschine bedient und sich von dem des Dokuments unterscheidet). Deaktivieren Sie **Set stock and WCS now** (standardmäßig eingeschaltet), um die Seiten Stock und Work origin zu überspringen: Die Aufspannung verwendet dann die Standardwerte, und ein zuvor eingegebener Block oder Nullpunkt wird nicht angewendet.
2. **Stock**: Aktivieren Sie **Replace stock with a block** (erste Aufspannung) oder **Define a block** (spätere Aufspannung), um einen an den Achsen ausgerichteten Block über **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** und **Bottom Z** zu platzieren.
3. **Work origin**: Aktivieren Sie **Place the origin at XYZ**, um **Origin X**, **Origin Y** und **Origin Z** festzulegen und dabei die vorhandene Orientierung beizubehalten (für die Auswahl im Ansichtsfenster oder Änderungen der Orientierung verwenden Sie den normalen Editor).
4. **Review**: prüft die Zusammenfassung der Aufspannung vor **Finish**. Wenn Sie die erste Aufspannung erstellen und nicht zugewiesene Arbeitsgänge vorhanden sind, aktivieren Sie **I understand these changes affect unassigned operations**, um fortzufahren.

Das Assistentenfenster behält eine feste Höhe des Inhalts- und des Statusbereichs, sodass **Back**, **Next**, **Finish** und **Cancel** in einer Zeile bleiben. Jeder Grund, aus dem Sie nicht fortfahren können, erscheint als schlichter Hinweis, nicht als Fehler, und **Next** und **Finish** sind die primären Schaltflächen. Der Assistent des MCP-Werkzeugs lässt den Postprozessor ungesetzt.

<a id="machines"></a>

## Maschinen

Die Arbeitsbereich-Schaltfläche in der Gruppe Setup montiert eine integrierte Maschine für Fräsen, Drehen, Dreh-Fräsen, Plasmaschneiden, Drahterosion, Senkerosion oder Laserschneiden, und das Menüband zeigt nur die Arbeitsgänge, die diese Maschine ausführen kann. Dreh-Fräsen bedeutet eine Drehmaschine mit angetriebenen Werkzeugen, nicht das Drehen auf einer Fräsmaschine: siehe [Dreh-Fräsen](@/guide/check-and-post/machines.md#mill-turn). CamCraft liefert außerdem Maschinendateien für mehrere Tormach-Fräsmaschinen mit. Das Fenster **Machines**, das sich über den Maschinenknoten einer Aufspannung im Browser öffnet, dient zum Auswählen und Bearbeiten der Maschine. Seine Seite **Library** durchsucht, validiert und bearbeitet `.mch`-Maschinendateien. Was jede Art erlaubt, finden Sie unter [Maschinentypen](@/guide/check-and-post/machines.md).

Das Fenster **Machines** hat zwei Seiten: **This setup** und **Library**. Es öffnet sich auf **This setup**. Die Seite Library hat ein Suchfeld und die Quellen-Schaltflächen **All**, **Shipped**, **My machines**, **In project** und **Favourites**. Die Tabelle darunter hat eine Gruppe für jede Maschinenart: Fräsmaschine, Drehmaschine, Dreh-Fräsmaschine, Plasma, Wasserstrahl, Laser, Drahterosion und Senkerosion. **My machines** listet die Maschinendateien auf, die Sie hinzugefügt haben. Eine Maschinendatei, die Sie hinzufügen (neu, kopieren, importieren), erhält einen Stern, und Sie können ihn entfernen. **Favourites** listet die mit Stern markierten Maschinen auf; die Seite öffnet sich dort, wenn eine Maschine einen Stern hat, sonst auf **All**. Die Maschine, die die Aufspannung verwendet, bleibt bei jeder Schaltfläche in der Liste. Eine Suche oder eine Quellen-Schaltfläche öffnet jede Gruppe, die einen Treffer enthält. Die Detailkarte zeigt die Eigenschaften der ausgewählten Maschine. **New...** in der Fußzeile listet die Arten auf und beginnt eine neue Maschinendatei dieser Art. Die Fußzeile bleibt sichtbar, während Sie in der Tabelle oder der Karte scrollen.

Ein einfacher Klick wählt eine Maschine zum Ansehen aus und ändert die Aufspannung nicht. Die Liste **Use for** oben auf der Seite nennt die aktive Aufspannung, und die Schaltfläche in der Fußzeile lautet **Use for <setup>** mit diesem Namen. Klicken Sie auf die Schaltfläche oder doppelklicken Sie auf eine gültige, nicht montierte Zeile in der Tabelle, um die ausgewählte Maschine der aktiven Aufspannung in einem einzigen Rückgängig-Schritt zuzuweisen (Ctrl+Z oder Cmd+Z stellt die vorherige Maschine wieder her). Das Fenster kann eine Aufspannung anzeigen, die nicht die aktive ist. Dann zeigt die Seite Library `<setup> is not the active setup` an, und die Schaltfläche und der Doppelklick schreiben trotzdem die Maschine der aktiven Aufspannung. Wenn die ausgewählte Maschine bereits montiert ist, ist die Schaltfläche deaktiviert, und `Cannot assign:` weist darauf hin. Eine Maschine, die die Validierung nicht besteht, zeigt `Cannot assign - fails validation`; ihre Ablehnungsgründe stehen als Zeilen unter Issues.

Die Maschinenliste, die Werkzeughalterliste im Fenster der Werkzeugbibliothek, die Materiallisten der Schnittdatenzeilen und die Listen der Quellwerkzeuge und Werkzeughalter im Werkzeugassistenten haben ein Textfeld oben in der geöffneten Liste. Beim Tippen werden die Einträge gefiltert (ohne Beachtung der Groß- und Kleinschreibung, beliebiger Teil des Namens); die Pfeiltasten bewegen die Auswahl, Enter wählt aus, und Escape schließt die Liste und behält den alten Wert bei.

Eine Maschinendatei gibt Daten wie Verfahrweg der Achsen, Drehzahlbereich der Spindel und Unterstützung für Gewindebohren ohne Ausgleichsfutter an. CamCraft prüft ein Programm vor der Ausgabe durch den Postprozessor gegen die Daten, die die montierte Maschine angibt. Eine Maschinendatei ist keine Garantie dafür, dass eine reale Maschine sicher betrieben werden kann: Prüfen Sie ihre Zahlenwerte anhand des Handbuchs Ihrer Maschine.

## Aufspannungen auf verschiedenen Maschinen

Aufspannungen können auf verschiedenen Maschinen oder Postprozessoren liegen. Jede solche Gruppe wird auf ihrer eigenen Maschine generiert, und Post schreibt eine NC-Datei pro Maschine und Postprozessor, die jeweils gegen ihre eigene Maschine geprüft wird.

<a id="setup-sheets"></a>

## Aufspannpläne

Die Seite Setups listet die Werkzeuge jeder Aufspannung in der Reihenfolge der Werkzeugwechsel auf, mit den Schnitt- und Eilgangwegen und der geschätzten Zeit. **Export setup sheets…** schreibt eine Textseite pro Aufspannung. Beim Ausgeben mit dem Postprozessor werden sie nicht geschrieben.

Jeder generierte Arbeitsgang zeigt außerdem seine eigene geschätzte Zeit an: in seiner Zeile im Browser ("est 2:06"), in der Statusleiste seiner Seite Properties und in seiner Zeile unter seinem Werkzeug in der Liste Tool, wobei Schnitt- und Eilgangzeit getrennt sind (die Schnittzeit enthält die Verweilzeiten der Bearbeitungszyklen). Ein veralteter, fehlgeschlagener, blockierter oder nie generierter Arbeitsgang zeigt keine Zeit ("stale" oder "-"), niemals 0. Jede Werkzeugzeile der Liste Tool ist die Summe seiner Arbeitsgänge plus 20 s für jedes Laden des Werkzeugs, das als eigene Zeile "tool change" angezeigt wird. Solange ein Arbeitsgang veraltet ist, zählt seine alte Werkzeugbahn weiterhin in der Werkzeugzeile mit, daher ergeben die Zeilen der Arbeitsgänge in der Summe nicht den Wert der Werkzeugzeile, bis Sie ihn neu generieren. Über MCP gibt `get_job` für jeden aktuellen Arbeitsgang `est_s`, `est_cut_s` und `est_rapid_s` in Sekunden an.

Unter der Zeile eines Arbeitsgangs, bei dem **Entry positions (pre-drilled)** eingeschaltet ist, weist das Blatt den Bediener an, zuerst die Eintauchbohrungen zu bohren. Bei einer aktuellen Werkzeugbahn, die in gebohrte Löcher eintaucht, listet es jedes Eintauchen auf: seine Position, das dortige tiefste Z des Eintauchens, den Durchmesser des Bohrers sowie den Namen und das Werkzeug des Arbeitsgangs Drill. Wenn die Werkzeugbahn in kein gebohrtes Loch eintaucht (zum Beispiel weil der Bohrer zu schmal ist), weist das Blatt darauf hin und gibt an, dass das Eintauchen des Arbeitsgangs bestehen bleibt. Wenn die Werkzeugbahn nicht aktuell ist, gibt das Blatt an, dass die Eintauchpositionen nicht bekannt sind: Generieren Sie den Arbeitsgang. Die Positionen sind die Stellen, an denen eine gerade Abwärtsbewegung des Arbeitsgangs im Vorschub innerhalb von 0.001 mm auf eine solche eines früheren Arbeitsgangs Drill in derselben Aufspannung trifft. Ein Arbeitsgang ohne diesen Schalter gibt nichts aus.

Welche Einheit und welchen Nullpunkt jede Zahl verwendet, finden Sie unter [Einheiten und Koordinaten](@/guide/reference/units-and-coordinates.md).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
