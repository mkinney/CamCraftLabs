+++
title = "Glossar"
description = "Was die Begriffe von CamCraft bedeuten, in den Worten der App, jeweils mit der Handbuchseite, die den Begriff behandelt."
weight = 2
aliases = ["guide/glossary/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Jeder Eintrag sagt, wie CamCraft den Begriff verwendet, und verweist auf die Handbuchseite, die ihn ausführlich behandelt. Die Begriffe sind alphabetisch geordnet.

**Adaptive.** Eine Art von Arbeitsgang beim 2D-Fräsen, die einen Bereich durch Schruppen in adaptiven Durchgängen bearbeitet, und außerdem eine der Strategien für die 3D-Tasche. Siehe [Arbeitsgänge](@/guide/operations/_index.md).

**Capabilities.** Die Maske, die ein `.cps`-Postprozessor in seinem Manifest deklariert: 1 für Fräsen und 2 für Drehen. Ein Postprozessor, der keine Maske deklariert, gilt als nicht zum Drehen geeignet, sodass CamCraft nie errät, was ein Dialekt beherrscht. Siehe [Postprozessor-Ausgabe](@/guide/check-and-post/posting.md#post-processors).

**Übernommenes Rohteil.** Das Material, das eine Aufspannung zurücklässt. Eine spätere Aufspannung kann es anstelle des ursprünglichen Rohteils als Rohteilquelle verwenden, sodass Verifikation und Restmaterialbearbeitung das bereits abgetragene Material berücksichtigen. Neue Aufspannungen können außerdem das Rohteil und den Werkstücknullpunkt aus der aktiven Aufspannung übernehmen. Siehe [Aufspannungen](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Kollision.** Eine Bewegung, die gegen eine Spannvorrichtung stößt. Der Postprozessor prüft das gesamte Programm auf Kollisionen und verweigert das Schreiben des Programms, wenn eine Bewegung eine Kollision verursacht. Siehe [Postprozessor-Ausgabe](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**CL-Daten.** Cutter Location Data: die neutrale Liste der Werkzeugpositionen, die das CAM erzeugt, bevor ein Postprozessor sie in G-Code umwandelt. Siehe [Vom Modell zur Maschine](@/guide/model-to-machine.md#the-five-steps).

**Dialekt.** Die eigene G-Code-Variante der Steuerung, die ein Postprozessor-Skript schreibt. Die Seite Post bietet die Dialekte nach Namen an. Siehe [Postprozessor-Ausgabe](@/guide/check-and-post/posting.md#post-processors).

**Trockenlauf.** Ein Programm ohne Zerspanung ausführen (ein Luftschnitt), um Alarme und falsche Bewegungen gefahrlos zu finden. Siehe [Vom Modell zur Maschine](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Ein separater Konverter von nativen CAD-Dateien in SolidCraft-Konstruktionen (`.sc`). Er gehört nicht zu CamCraft. Siehe [Vom Modell zur Maschine](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Berechnet die Werkzeugbahn eines Arbeitsgangs und prüft sie. Ein Generate, das keine sichere Werkzeugbahn erzeugen kann, bricht mit einer Meldung ab, die die fehlerhafte Einstellung oder Geometrie nennt, und hinterlässt nie eine unvollständige Werkzeugbahn. Siehe [Arbeitsgänge](@/guide/operations/_index.md#generating).

**Konturverletzung.** Material, das vom Bauteil abgetragen wird, wo das Programm in das Modell schneidet, sodass ein Schnitt ins Modell entsteht. Der Postprozessor lehnt ein Programm mit einer Konturverletzung ab, und Deviate zeigt, wo sie liegt. Siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md#common-post-refusals).

**Werkzeughalter.** Der Werkzeughalter, der das Schneidwerkzeug spannt. Ein Halterprofil wird im Werkzeugeditor gezeichnet oder aus der Halterbibliothek übernommen, und ein Halter, der das Bauteil berührt, wird am Arbeitsgang mit einer Warnung gekennzeichnet. Das Handbuch enthält Einzelheiten unter [Werkzeuge und Werkzeugbibliotheken](@/guide/set-up/tools.md#holders-and-profiles).

**Halterkörper.** Der Körper des Halters, also der Abschnitt oberhalb seiner Nase, den die Registerkarte Body des Werkzeugeditors zeichnet. Er wird wie der übrige Werkzeughalter gegen das Bauteil geprüft. Siehe [Werkzeuge und Werkzeugbibliotheken](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Angetriebene Werkzeuge.** Ein angetriebenes Werkzeug im Werkzeugrevolver einer Drehmaschine oder einer Dreh-Fräs-Maschine. Wenn eine Werkzeugbahn C-Winkel der Hauptspindel angibt, ist es eine Bearbeitung mit angetriebenem Werkzeug: Das S-Wort treibt das angetriebene Werkzeug an, und das Werkstück dreht sich nur über C. Siehe [Aufspannungen](@/guide/set-up/setups.md#machines).

**MCP.** Das Model Context Protocol. `camcraft-cli mcp` stellt CamCraft als MCP-Server bereit, sodass ein KI-Agent es ohne Benutzeroberfläche über dieselben rückgängig zu machenden Befehle steuern kann, die auch das Fenster verwendet. Siehe [Postprozessor-Ausgabe](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** In CamCraft eine Drehmaschine (ein Multitasking-Drehzentrum), die auch mit angetriebenen Werkzeugen fräst, meist über eine C-Achse, sodass sie in einer Aufspannung fräst und dreht. Mill-turning in der Gruppe Setup zeigt sowohl die Arbeitsgang-Gruppen für das Fräsen als auch die für das Drehen. Die eingebaute Maschine ist `millturn.mch` (Multitasking 5-axis). Dasselbe Wort wird manchmal für das Drehen auf einer Fräsmaschine verwendet, das eine andere Aufspannung ist: siehe den entsprechenden Eintrag. Siehe [Aufspannungen](@/guide/set-up/setups.md#machines).

**Modell.** Ein importiertes 3D-Netz, eine STEP-Datei oder ein SolidCraft-Design (STL, OBJ, STEP, `.sc` oder `.solidcraft`), das das Teil beschreibt. Importieren Sie es mit **Model** in der Gruppe File. Siehe [Erster Start](@/guide/getting-started/first-run.md#a-first-toolpath).

**Native Datei.** Die eigene Datei eines CAD-Programms (`.f3d`, `.sldprt`) mit ihrer bearbeitbaren Feature-Historie. CamCraft öffnet sie nicht: Exportieren Sie STEP, oder konvertieren Sie die Datei mit Dutchman. Siehe [Vom Modell zur Maschine](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Arbeitsgang.** Ein Bearbeitungsschritt: ein Werkzeug, ein Bereich für den Schnitt und die Art des Schnitts, einzustellen auf den Registerkarten Geometry, Heights, Passes, Lead in / Lead out, Feeds und (bei einigen Arten) Machine. Siehe [Arbeitsgänge](@/guide/operations/_index.md).

**Teil.** Das physische Stück, das bearbeitet wird. Die Modelle beschreiben es, das Rohteil wird durch Schnitte in seine Form gebracht, und Deviate vergleicht das bearbeitete Rohteil damit. Siehe [Erster Start](@/guide/getting-started/first-run.md#a-first-toolpath).

**Post.** Ein Postprozessor: ein `.cps`-Skript, das die Arbeitsgänge in das NC-Programm einer bestimmten Steuerung umwandelt. Eine Aufspannung wählt ihren Postprozessor auf der Seite Post oder lädt mit **Load post (.cps)** einen eigenen. Siehe [NC-Ausgabe](@/guide/check-and-post/posting.md#post-processors).

**Verringerte Modelltreue.** Ein STEP-Modell, das mit einem gröberen Netz importiert wurde, als der Importer zusagt. Die Modellseite kennzeichnet es, und die Programmfreigabe verweigert die Ausgabe über den Postprozessor auf der Grundlage von Prüfergebnissen, für die sie nicht einstehen kann, bis das Modell erneut mit einem höheren Schrittbudget importiert wird. Siehe [Erster Start](@/guide/getting-started/first-run.md#a-first-toolpath).

**Ablehnung.** CamCraft lehnt eine Aktion ab, die es nicht sicher machen kann. Eine abgelehnte Postprozessor-Ausgabe, Änderung oder Erzeugung schreibt nichts und nennt ihren Grund; sie ist kein Absturz. Siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md).

**Restmaterial.** Das nach den früheren Arbeitsgängen noch nicht zerspante Material, von dem spätere Arbeitsgänge und die Restmaterialbearbeitung ausgehen. **Frame rest** richtet die Ansicht auf die ungünstigste noch unbearbeitete Stelle. Siehe [Arbeitsgänge](@/guide/operations/_index.md#checking).

**Aufspannung.** Eine Art, wie das Teil auf einer Maschine gehalten wird: ihr Rohteil, ihr Werkstücknullpunkt, ihre Maschine, ihr Postprozessor, ihre Vorrichtungen, Werkzeuge und Arbeitsgänge. Siehe [Aufspannungen](@/guide/set-up/setups.md).

**Aufspannplan.** Eine Textseite zu einer Aufspannung, die deren Werkzeuge in der Reihenfolge der Werkzeugwechsel auflistet, mit den Schnitt- und Eilganglängen und der geschätzten Zeit. **Export setup sheets…** schreibt diese Pläne; die NC-Ausgabe tut das nicht. Siehe [Aufspannungen](@/guide/set-up/setups.md#setup-sheets).

**Einzelsatz.** Eine Betriebsart der CNC-Steuerung, die eine Zeile ausführt und dann wartet. So lässt sich ein neues Programm sicher schrittweise abfahren. Siehe [Programm einfahren](@/guide/fundamentals/proving-out.md).

**Veraltet.** Ein Arbeitsgang, dessen Werkzeugbahn nicht mehr zu seinen Eingaben passt: Modell, Rohteil, Werkzeug, Werkstücknullpunkt oder seine eigenen Einstellungen wurden nach dem Erzeugen geändert. Ein veralteter Arbeitsgang blockiert die NC-Ausgabe, bis er neu erzeugt wird. Siehe [Arbeitsgänge](@/guide/operations/_index.md#generating).

**Schnitttiefe.** Die Tiefe des Schnitts je Durchgang entlang der Werkzeugachse, eine Einstellung auf der Registerkarte Passes. Siehe [Arbeitsgänge](@/guide/operations/_index.md#the-settings-tabs).

**Seitliche Zustellung.** Der seitliche Abstand zwischen benachbarten Durchgängen, eine Einstellung auf der Registerkarte Passes. Auto wendet das Rautiefengesetz an, wo die Arbeitsgangart es anbietet. Siehe [Arbeitsgänge](@/guide/operations/_index.md#the-settings-tabs).

**Auskraglänge.** Die Länge von der Werkzeugspitze bis zur Stirnfläche der Nase des Werkzeughalters: die Spannut plus der Schaft, dargestellt im Werkzeughalterprofil des Werkzeugs. Siehe [Werkzeuge und Werkzeugbibliotheken](@/guide/set-up/tools.md#holders-and-profiles).

**Rohteil.** Der Rohblock, aus dem das Teil herausgearbeitet wird: ein Quader, ein Zylinder oder die Kopie eines Modells, festgelegt mit **Stock** in der Gruppe Setup. Verify und die Simulation zerspanen es. Siehe [Aufspannungen](@/guide/set-up/setups.md).

**Aufmaß.** Material, das am Teil stehen bleibt, damit ein späterer Arbeitsgang es abträgt, einzustellen als **Stock to leave** auf der Registerkarte Passes. Siehe [Arbeitsgänge](@/guide/operations/_index.md#the-settings-tabs).

**Werkzeugnummer.** Die `T`-Nummer, die ein Programm aufruft (auch Platznummer genannt). Sie muss zu dem Werkzeug passen, das an diesem Platz in der Maschine geladen ist, und zur Zeile des Werkzeugs in der Werkzeugtabelle der CNC-Steuerung. Siehe [Werkzeuge und Werkzeugbibliotheken](@/guide/set-up/tools.md).

**Werkzeugkorrektur.** Die gemessene Länge (`H`) und der gemessene Radius (`D`) eines Werkzeugs, in der CNC-Steuerung unter seiner Werkzeugnummer gespeichert. Siehe [Vom Modell zur Maschine](@/guide/model-to-machine.md#at-the-machine).

**Werkzeugspindel.** Die Spindel, die den Fräser dreht, im Gegensatz zur Arbeitsspindel, die das Spannfutter trägt. Das S eines Postprozessors für das Fräsen steuert sie an. Siehe [Aufspannungen](@/guide/set-up/setups.md#machines).

**Werkzeugbahn.** Die Fräserbewegungen, die ein Arbeitsgang erzeugt und am Arbeitsgang zwischenspeichert. **Paths** zeigt alle zwischengespeicherten Werkzeugbahnen gleichzeitig. Siehe [Arbeitsgänge](@/guide/operations/_index.md#generating).

**Drehen auf der Fräsmaschine.** Eine Fräsmaschine, die als Drehmaschine genutzt wird: Das Teil dreht sich in der Hauptspindel der Fräsmaschine, die Drehwerkzeuge stehen auf dem Maschinentisch, und jedes Werkzeug hat seinen eigenen Werkstücknullpunkt. Manche Betriebe nennen auch dies "mill-turn", aber es ist nicht die Art Mill-turn von CamCraft (angetriebene Werkzeuge auf einer Drehmaschine). CamCraft hat dafür bei einer Aufspannung auf der Fräsmaschine einen Modus mit dem Teil in der Spindel, der sich nur über MCP einstellen lässt. Die Nase der Spannzange und die benachbarten Werkzeuge auf dem Maschinentisch werden noch nicht auf Kollision geprüft: Prüfen Sie diese Sicherheitsabstände selbst.

**Verify.** Die Prüfung des gesamten Programms, bevor es geschrieben wird: Das simulierte Rohteil hat keine Konturverletzung, keine Bewegung trifft eine Vorrichtung, und keine Bewegung überschreitet eine Grenze, die die eingebundene Maschine angibt. Siehe [NC-Ausgabe](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Das Werkstückkoordinatensystem, in dem das Programm geschrieben ist. Jede Aufspannung besitzt eines, und der Postprozessor bezeichnet es mit G54 bis G59. Siehe [Aufspannungen](@/guide/set-up/setups.md#work-offset).

**Werkstücknullpunkt.** Die Lage des Werkstückkoordinatensystems (WCS) auf dem Rohteil, festgelegt mit **Origin** in der Gruppe Setup. Höhen, die vom Werkstücknullpunkt aus gemessen werden, lesen die Nullpunktverschiebung der Aufspannung. Siehe [Aufspannungen](@/guide/set-up/setups.md#work-offset).

**Arbeitsspindel.** Die Spindel, die an einer Drehmaschine oder Mill-turn-Maschine das Spannfutter trägt. Ein Abschnitt für das Drehen wird auf ihr eröffnet, und eine konstante Drehzahl (G97) oberhalb der für das Spannfutter der Aufspannung zulässigen Drehzahl wird abgelehnt und nicht gedeckelt. Siehe [Aufspannungen](@/guide/set-up/setups.md#machines).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
