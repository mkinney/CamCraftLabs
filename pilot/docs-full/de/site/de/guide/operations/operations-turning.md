+++
title = "Arbeitsgänge für das Drehen"
description = "Ein Abschnitt je Art des Drehens: wofür sie dient, ihre wichtigsten Einstellungen und Standardwerte, das Werkzeug, das sie verwendet, und die Ablehnungen, die Ihnen am ehesten begegnen."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Seite ist die Referenz für die Arten in der Gruppe **Turning** des Menübands für [Arbeitsgänge](@/guide/operations/_index.md): Plandrehen, Profil-Schruppen, Profil-Schlichten, Einstich-Schruppen, Einstich-Schlichten, Abstechen, Gewindedrehen, Fase, Kegel, Multi-Pass, Formdrehen und Aufbohren. Das Menüband zeigt sie bei einem Dokument für eine Drehmaschine oder für Dreh-Fräsen (angetriebene Werkzeuge). Zu den Registerkarten selbst siehe jene Seite; was eine Ablehnung allgemein bedeutet, siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md).

> **Zwei Bedeutungen von „Mill-turn“.**
>
> - **Dreh-Fräsen (angetriebene Werkzeuge)**: eine Drehmaschine oder ein Multitasking-Zentrum zum Drehen, das auch mit angetriebenen Werkzeugen in seinem Revolverkopf fräsen kann (Fräsen), meist mit einer C-Achse und manchmal einer Y-Achse. Dies ist die Maschinenart, die CamCraft **Mill-turn** nennt: die eingebaute `millturn.mch` (Multitasking 5-axis) und die Registerkarte **Mill-turning** im Menüband.
> - **Drehen auf einer Fräsmaschine**: eine Fräsmaschine, die als Drehmaschine verwendet wird. Das Bauteil dreht sich in der Arbeitsspindel der Fräsmaschine, die Drehwerkzeuge stehen auf dem Maschinentisch, und jedes Werkzeug hat seinen eigenen Werkstücknullpunkt. Dieser Modus der Aufspannung ist über MCP verfügbar, entsprechend der Untersuchung in #2580. Er erlaubt das Drehen und Drill (Bohrer auf Mitte), lehnt aber das Fräsen und das Bohren von Querbohrungen ab. Der vollständige Ablauf in der Benutzeroberfläche und beim Postprozessor-Lauf ist noch nicht verfügbar.
>
> In dieser Anleitung bedeutet „Mill-turn“ immer die Art mit angetriebenen Werkzeugen.

Längen sind in mm angegeben (Zoll in einem Zoll-Dokument), Vorschübe in mm/min (in/min). Mit den folgenden Standardwerten beginnt ein neu angelegter Arbeitsgang: Vorschub 1200, Vorschub beim Eintauchen 300, Sicherheitshöhe 25 über der Oberseite des Rohteils, Top of Part Z (Oberkante Bauteil Z) an der Modelloberseite, die untere Höhe (Bottom of Part Z, Unterkante Bauteil Z, oder Parting Plane Z, Abstechebene Z) an der Modellunterseite und Toleranz 0.05. Plandrehen ist die Ausnahme: Es beginnt an der Oberseite des Rohteils und dreht bis zur Modelloberseite plan. Ein Arbeitsgang, dessen Art geändert wurde, behält die Zahlen, die er bereits hatte.

Blau zeigt den Verfahrweg des Arbeitsgangs; gestricheltes Orange zeigt Anfahrt und Rückzug; Grau zeigt das Werkstück. Diese Schemazeichnungen sind keine erzeugten NC-Werkzeugbahnen und haben keinen Maßstab.

## Was allen Arten des Drehens gemeinsam ist

**Startpunkt und Punkt für den Werkzeugaustritt.** Eine Art des Drehens arbeitet mit dem um seine Achse gedrehten Modell: Ihre Grenze ist die Silhouette des gedrehten Profils selbst, gelesen zwischen den beiden Höhen, und die Einstellungen zur Begrenzung (Boundary) gelten nicht. Jede Art außer Gewindedrehen nimmt auf der Registerkarte Geometry einen **Start point** und einen **Exit point** an, jeweils ein Punkt in der (Z, X)-Ebene der Drehmaschine (MCP: `picks`, wobei jeder Auswahlpunkt sein `z` angibt und der Radius um die Drehachse gelesen wird). Der erste Durchgang beginnt am Startpunkt, und der letzte Durchgang endet mit dem Werkzeugaustritt am Austrittspunkt. Ist kein Punkt angegeben, ist die Werkzeugbahn dieselbe wie zuvor. Gewindedrehen behält seine eigene Regel für den Start. Ein Punkt, der nicht verwendet werden kann, wird abgelehnt, und die Meldung nennt den Arbeitsgang und den Punkt:

- Plandrehen, Profil-Schruppen, Profil-Schlichten, Fase, Kegel und Multi-Pass (die Arten mit Schneidenecke an einer Wendeschneidplatte): Der Punkt muss in der Luft liegen (Leerschnitt), der Eilgang zu ihm und von ihm weg darf die Stange nicht kreuzen, und der Vorschub zwischen dem Punkt und dem Schnitt muss die Schneidenecke vom Bauteil fernhalten. Ein unmöglicher Punkt wird abgelehnt, und die Meldung nennt ihn.
- Einstich-Schruppen und Einstich-Schlichten: Die Klingenregel prüft die Breite der Klinge, nicht einen einzelnen Kreis. Abgelehnt werden: ein Punkt innerhalb des Stangenradius oder um die halbe Klingenbreite vor dem freien Ende der Stange, ein Eilgang, der die Stange kreuzt, ein Vorschub, dessen Band das Bauteil samt Aufmaß berührt (sodass eine Seite der Klinge durch eine Wand des Einstichs fahren würde), ein Vorschub, der nicht in Längsrichtung der Klinge ankommt, und ein Punkt auf einer Werkzeugbahn der Klinge, die einen Bogen enthält.
- Abstechen behält die Mitte der Schnittfuge, beide Flanken der Klinge und das ausgewählte Stück bei; die abschließende Prüfung der Schnittfuge läuft über die gesamte Werkzeugbahn. Formdrehen behält das Kronenprofil und den radialen Schnitt in jedem Tal bei, und bei einer Änderung in Z liegt der Verfahrweg im Leerschnitt auf dem gewählten Radius. Das Ausdrehen nimmt bei der radialen Anfahrt oder Wegfahrt zwischen der zentrierten Schneidenecke und der Wand einen Radius an und, beim Radius der zentrierten Schneidenecke, ein Z entlang der axialen Strecke. Das Ausdrehen prüft Schneidenecke, Kopf und Schaft gegen das Bauteil, das Rohteil und die fertigen Schnitte und lehnt eine diagonale Strecke ab, die es nicht nachweisen kann. Die Prüfung der vollständigen Wendeschneidplatte schließt feststehende Vorrichtungen und rotierende Spannbacken ein, und der Postprozessor-Lauf wiederholt sie gegen die aktuelle Lage der Vorrichtung. Ein Auswahlpunkt kann neben einer örtlichen Stufe abgelehnt werden, weil der Hüllbereich für den Sicherheitsabstand bei den Arten für die Außenbearbeitung vorsichtig bemessen ist.

**Das Werkzeug.** Jede Art prüft ihre Werkzeugart: Plandrehen, Profil-Schruppen, Profil-Schlichten, Fase, Kegel und Multi-Pass verwenden eine Wendeschneidplatte zum Drehen; Einstich-Schruppen, Einstich-Schlichten und Abstechen eine Klinge zum Einstechen; Gewindedrehen eine Wendeschneidplatte für Gewinde; Formdrehen eine Formlehre; Aufbohren eine Bohrstange. Ein falsches Werkzeug wird abgelehnt, und die Meldung nennt es ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). Der Eckenradius der Wendeschneidplatte, die Breite der Klinge, Breite und Flankenwinkel der Gewindeplatte sowie Bandbreite und Kronenradius der Formlehre werden am Werkzeug eingestellt, nicht am Arbeitsgang.

**Die Spindelachse.** Die Drehmaschine programmiert jeden Durchmesser um die Welt-Z-Achse über den Werkstücknullpunkt. Ein Bauteil, dessen Achse um mehr, als der Postprozessor ausgeben kann, gegen die Welt-Z-Achse geneigt ist oder neben dem Nullpunkt liegt, wird abgelehnt, vor der Erzeugung und erneut beim Postprozessor: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (die Drehachse des Bauteils ist nicht die Arbeitsspindel der Drehmaschine: Sie ist gegen die Welt-Z-Achse geneigt; richten Sie die Achse des Bauteils an der Welt-Z-Achse aus und verschieben Sie den Werkstücknullpunkt darauf).

**Schnittgeschwindigkeit und Vorschub pro Umdrehung.** Für eine Wendeschneidplatte zum Drehen, eine Klinge zum Einstechen, eine Formlehre oder eine Bohrstange können auf der Werkzeugseite Daten für das Drehen angegeben werden: **Surface speed** (m/min, ft/min in einem Zoll-Dokument), **Feed per rev** (mm/rev) und eine eigene **Max rpm**. Ist die Schnittgeschwindigkeit angegeben, gibt der Postprozessor bei jeder Art des Drehens außer Gewindedrehen konstante Schnittgeschwindigkeit (G96) aus; ohne diese Angabe wird die Drehzahl des Werkzeugs ausgegeben (G97). Gewindedrehen läuft immer mit konstanter Drehzahl: Ein synchronisierter Durchgang braucht sie. Der Vorschlag auf der Registerkarte Feeds liest den Umlaufdurchmesser des Rohteils; wird er übernommen, setzt er die Vorschübe in mm/min, die als Vorschub pro Umdrehung aus der Tabelle ausgegeben werden.

**Die Drehzahlgrenze.** Eine Aufspannung kann die zulässige Höchstdrehzahl ihres Spannfutters oder ihrer Spannzange angeben (die Zeile für die Spannmittel auf der Seite Setups). Die konstante Schnittgeschwindigkeit wird auf den niedrigsten Wert aus der Grenze der Maschine, der des Werkzeugs und dieser Grenze beschränkt. Ein Abschnitt mit konstanter Drehzahl darüber wird beim Postprozessor abgelehnt, niemals stillschweigend gekappt: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating" (der Arbeitsgang dreht das Werkstück schneller, als es das Maximum der Spannmittel dieser Aufspannung erlaubt; verringern Sie die Drehzahl des Werkzeugs oder geben Sie den tatsächlichen Nennwert des Spannfutters an).

**Der Werkzeughalter.** Der Körper eines in der Drehmaschine gehaltenen Werkzeugs wird bei jeder Bewegung gegen das Rohteil in seinem jeweils aktuellen Zustand geprüft; nur die schneidende Kontaktfläche darf den Werkstoff berühren.

**Nicht auf der Arbeitsspindel.** Ein Postprozessor für Drehmaschinen dreht das Werkstück für die Arten des Drehens und für Drill (Bohrer) auf der Spindelachse. Eine Art des Fräsens, die an einen Postprozessor für Drehmaschinen geschickt wird, wird abgelehnt ("a <kind> operation would be posted on the work spindle
- ..."), es sei denn, ihre Werkzeugbahn gibt einen C-Winkel an: Das ist Arbeit mit angetriebenem Werkzeug, bei der sich das Werkzeug dreht (kein Drehen des Werkstücks) und das Werkstück auf C gehalten wird.

## Plandrehen

<!-- catalog:examples:start -->
**Beispielfälle**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Seitenansicht radialer Durchgänge beim Plandrehen des Endes einer rotierenden Stange.](../../../operation-paths.svg#Facing)

**Zweck:** das Ende der Stange senkrecht zur Achse plandrehen, mit Zustellschritten von der Oberseite des Bauteils bis zur Plandrehebene. Wählen Sie es, um das Ende vor der Bearbeitung des Profils zu säubern; eine Profil-Art dreht entlang der Stange, nicht quer über ihr Ende.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z / Top of Part Z / Facing Plane Z (Sicherheitshöhe Z / Oberkante Bauteil Z / Plandrehebene Z) | 25 über der Oberseite des Rohteils / Oberseite des Rohteils / Modelloberseite |
| Höhen | Stepdown (axial infeed per rung) (Schnitttiefe (axiale Zustellung je Stufe)) | 0.5 |
| Durchgänge | Tolerance (Toleranz) | 0.05 |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) | 1200 / 300 |

Die Schnitttiefe muss unter dem doppelten Eckenradius der Wendeschneidplatte bleiben, sonst bliebe der Grat zwischen den Stufen stehen.

**Häufige Ablehnungen:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (die Schnitttiefe übersteigt die Reichweite der Schneidenecke; verringern Sie die Schnitttiefe); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (Plandrehen ist ein Bogen, keine Linie; ein solcher Eckenradius ist ein mathematischer Punkt, und ein Punkt kann nicht plandrehen); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (nichts zum Plandrehen; die Plandrehebene liegt auf oder über der Oberseite sowohl des Bauteils als auch seines Rohteils); "the facing ladder would run ... stations - the stepdown is far too fine ..." (die Stufenfolge beim Plandrehen hätte zu viele Stationen; die Schnitttiefe ist viel zu fein).

## Profil-Schruppen

<!-- catalog:examples:start -->
**Beispielfälle**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Seitenansicht aufeinanderfolgender Durchgänge zum Schruppen außerhalb eines gedrehten Profils.](../../../operation-paths.svg#ProfileRough)

**Zweck:** das Schruppen des Außenprofils über eine Folge radialer Stufen, wobei eine dünne Schicht für einen Durchgang zum Schlichten stehen bleibt. Wählen Sie es vor Profil-Schlichten; wählen Sie Multi-Pass für Schruppen und Schlichten in einem Arbeitsgang.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe Z) / Top of Part Z (Oberkante Teil Z) / Bottom of Part Z (Unterkante Teil Z) | 25 über Rohteil-Oberkante / Modelloberkante / Modellunterkante |
| Höhen | Stepdown (radial shell per rung) (Schnitttiefe (radiale Schicht je Stufe)) | 0.5 |
| Höhen | Stock to leave (Aufmaß) | 0.25 |
| Durchgänge | Tolerance (Toleranz) | 0.05 |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) | 1200 / 300 |

Das Werkzeug taucht an einem Ende des Fensters ein (Eintauchen) und fährt am anderen Ende heraus.

„Kontur schruppen“ akzeptiert ein Rotationsteil mit einem Kegel und senkrechten Schultern. Eine Generierung, die ein solches Modell abgelehnt hat, weil dessen Normalen keine gemeinsame Rotationsachse hatten, passt jetzt den gemeinsamen Punkt der Facettennormalen innerhalb der üblichen Abstandstoleranz neu an und verwendet diese neue Anpassung nur, wenn jeder ursprüngliche Kontakt innerhalb dieser Toleranz bleibt. Die Richtungs- und Ablehnungsprüfungen behalten ihre Grenzen, und ein Teil mit einem großen außeraxialen Klumpen wird weiterhin abgelehnt, wobei die Meldung es namentlich nennt.

**Häufige Ablehnungen:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (die Schnitttiefe übersteigt die Reichweite der Schneidenecke: eine Kugel mit dem Radius ... räumt eine ... dicke Schicht ... – Schnitttiefe verringern); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (dieses Aufmaß ist abzutragendes Rohteilmaterial – die Kontur selbst gehört dem Schlichtdurchgang ...); "nothing to turn - the height window holds no length of the bar" (nichts zu drehen – das Höhenfenster enthält keine Länge der Stange); "the roughing ladder holds no rung" (die Schrupp-Stufenfolge enthält keine Stufe); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (die Schrupp-Stufenfolge würde ... radiale Stufen durchlaufen – die Schnitttiefe ist viel zu ...).

## Kontur schlichten

<!-- catalog:examples:start -->
**Beispielfälle**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Seitenansicht eines Schlichtdurchgangs entlang einer gedrehten Kontur.](../../../operation-paths.svg#ProfileFinish)

**Zweck:** eine Fahrt der Schneidenecke der Wendeschneidplatte entlang der fertigen Kontur. Wählen Sie diesen Arbeitsgang nach „Kontur schruppen“ (oder nach einem Rohteil, das bereits nahe am Fertigmaß ist).

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe Z) / Top of Part Z (Oberkante Teil Z) / Bottom of Part Z (Unterkante Teil Z) | 25 über Rohteil-Oberkante / Modelloberkante / Modellunterkante |
| Durchgänge | Tolerance (Toleranz) | 0.05 |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) | 1200 / 300 |

Es gibt keine Schnitttiefe: Eine einzige Fahrt ist das Muster.

**Häufige Ablehnungen:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (Konturdrehen ist ein Bogen, keine Linie – ein Eckenradius von ... ist ein mathematischer Punkt, und ein Punkt kann keine Kontur abfahren); "nothing to turn - the height window holds no length of the bar" (nichts zu drehen – das Höhenfenster enthält keine Länge der Stange); "the turned profile has nothing to ride" (an der gedrehten Kontur gibt es nichts abzufahren).

## Einstich schruppen

<!-- catalog:examples:start -->
**Beispielfälle**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Seitenansicht aufeinanderfolgender Eintauchbewegungen des Stechschwerts über einen Einstich.](../../../operation-paths.svg#GrooveRough)

**Zweck:** einen Einstich mit einem Einstechschwert Eintauchen für Eintauchen herstellen, wobei an den Wänden und an der Bodenfläche eine dünne Schicht stehen bleibt. Wählen Sie diesen Arbeitsgang statt „Kontur schruppen“, wo die Kontur eine Hinterschneidung hat (ein Einstich, den eine Wendeschneidplatte mit Schneidenecke nicht erreichen kann); zum Schlichten dient „Einstich schlichten“.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe Z) / Top of Part Z (Oberkante Teil Z) / Bottom of Part Z (Unterkante Teil Z) | 25 über Rohteil-Oberkante / Modelloberkante / Modellunterkante |
| Höhen | Stepdown (Schnitttiefe) | 0.5 |
| Höhen | Stock to leave (Aufmaß) | 0.25 |
| Durchgänge | Tolerance (Toleranz) | 0.05 |
| Feeds (Vorschübe) | Plunge feed (Eintauchvorschub) | 300 |

Die Breite des Stechschwerts ist die Schnittfuge: Der Einstich wird durch Schnitte an Mittelpositionen über das Fenster hinweg hergestellt.

**Häufige Ablehnungen:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (das Fenster ist ... lang und das Stechschwert ... breit – schmaler als das Stechschwert: ein Einstich passt nicht an die verlangte Stelle); "a blade of width ... cuts no band ..." (ein Stechschwert der Breite ... schneidet keinen Streifen ...); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (dieses Aufmaß ist abzutragendes Rohteilmaterial – die Bodenfläche ist die Bodenfläche; ein negatives Aufmaß gibt es nicht); "grooving needs a positive stepdown" (das Einstechen braucht eine positive Schnitttiefe); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (das Abfahren der Mittelpositionen würde mehr als ... Durchgänge benötigen – das Stechschwert ist viel zu schmal für das Fenster ...).

## Einstich schlichten

<!-- catalog:examples:start -->
**Beispielfälle**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Seitenansicht der Eintauchbewegungen des Stechschwerts bis zur fertigen Bodenfläche des Einstichs.](../../../operation-paths.svg#GrooveFinish)

**Zweck:** je Mittelposition ein Eintauchen bis zur Bodenfläche des Einstichs, ohne Aufmaß. Wählen Sie diesen Arbeitsgang nach „Einstich schruppen“.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe Z) / Top of Part Z (Oberkante Teil Z) / Bottom of Part Z (Unterkante Teil Z) | 25 über Rohteil-Oberkante / Modelloberkante / Modellunterkante |
| Durchgänge | Tolerance (Toleranz) | 0.05 |
| Feeds (Vorschübe) | Plunge feed (Eintauchvorschub) | 300 |

**Häufige Ablehnungen:** die Ablehnungen zu Fenster und Stechschwert von „Einstich schruppen“ sowie "nothing to groove - the height window holds no length of the bar" (nichts einzustechen – das Höhenfenster enthält keine Länge der Stange).

## Abstechen

<!-- catalog:examples:start -->
**Beispielfälle**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Seitenansicht einer radialen Werkzeugbahn beim Abstechen in Richtung Spindelachse.](../../../operation-paths.svg#Part)

**Zweck:** das fertige Teil mit einem Einstechschwert an der Abstechebene von der Stange abstechen. Die Stufenfolge läuft über die volle Höhe der Stange nach unten, und die letzte Stufe setzt die Spitze auf die Achse. Wählen Sie diesen Arbeitsgang zuletzt.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe Z) / Parting Plane Z (Abstechebene Z) | 25 über Rohteil-Oberkante / Modellunterkante |
| Höhen | Stepdown (radial infeed per rung) (Schnitttiefe (radiale Zustellung je Stufe)) | 0.5 |
| Durchgänge | Tolerance (Toleranz) | 0.05 |
| Durchgänge | The part is (Das Teil ist) | Abgetrenntes Stück |
| Durchgänge | Back stock (Rohteilzugabe hinten) | 0 |
| Feeds (Vorschübe) | Plunge feed (Eintauchvorschub) | 300 |
| Bar feeder (Stangenlader) | Load bar before the cut (Stange vor dem Schnitt laden) / Bar advance (Stangenvorschub) | off (aus) / Feeder stop (Anschlag des Stangenladers) |
| Bar feeder (Stangenlader) | Unload part after the cut (Teil nach dem Schnitt entladen) / Transfer to sub-spindle (an die Gegenspindel übergeben) | aus / aus |
| Bar feeder (Stangenlader) | Probe budget (Messtaster-Budget) | Aus |

**The part is** legt fest, welches Stück das fertige Teil ist. **Cut-off piece** behält das Stück, das vom freien Ende abgetrennt wird. **Chuck piece** behält das Stück im Spannfutter und sticht einen Stummel vom freien Ende ab. Die gesamte Schnittfuge bleibt auf der Abfallseite der Abstechebene.

**Back stock** verschiebt die gesamte Schnittfuge von der Abstechebene weg. Das Teil behält so viel Material an seiner Stirnfläche für ein späteres Plandrehen in einem Durchgang. Der Wert null legt die Flanke des Stechschwerts auf die Ebene.

Die Registerkarte Bar feeder (Stangenlader) formt keine Werkzeugbahn: Sie legt fest, was das vom Postprozessor ausgegebene Programm rund um den Schnitt signalisiert. **Transfer to sub-spindle** wird bei der Programmfreigabe auf einer Maschine abgelehnt, für die keine zweite Arbeitsspindel angegeben ist. Ein **Probe budget** lässt den Postprozessor eine Messung des fertigen Teils ausgeben und hält die Ausgabe zurück, wenn Material um mehr als dieses Budget über dem Modell steht.

**Häufige Ablehnungen:** "nothing to part - the parting plane stands off the end of the bar" (nichts abzustechen – die Abstechebene liegt außerhalb des Endes der Stange); "nothing to part - the parting plane stands in the air past the bar's top" (nichts abzustechen – die Abstechebene liegt in der Luft oberhalb der Oberkante der Stange); "parting needs a positive stepdown" (das Abstechen braucht eine positive Schnitttiefe).

## Gewindedrehen

<!-- catalog:examples:start -->
**Beispielfälle**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Ansicht synchronisierter schraubenförmiger Durchgänge beim Gewindedrehen an einer rotierenden Stange.](../../../operation-paths.svg#Threading)

**Zweck:** Gewindedrehen mit einschneidigem Werkzeug eines modellierten Gewindes (ein rotierter V-Profilschnitt) mit einer Gewinde-Wendeschneidplatte, in Durchgängen mit zunehmender Tiefe. Jeder Durchgang läuft in Richtung Spannfutter.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe Z) / Top of Part Z (Oberkante Teil Z) / Bottom of Part Z (Unterkante Teil Z) | 25 über Rohteil-Oberkante / Modelloberkante / Modellunterkante |
| Durchgänge | Tolerance (Toleranz) | 0.05 |
| Durchgänge | Pitch (Steigung) | 2 |
| Durchgänge | Depth (Tiefe) | 1.08 |
| Durchgänge | Infeed (Zustellung) | 0.4 |
| Durchgänge | Hand (Gangrichtung) | Right hand (Rechtsgewinde) |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) | 1200 / 300 |

Der Winkel des V kommt vom Werkzeug (dessen Formwinkel), nicht vom Arbeitsgang. Der Postprozessor gibt Rechtsgewinde unter M03 aus, Linksgewinde unter M04, wobei die Wendeschneidplatte für die umgekehrte Drehrichtung montiert ist. Beim Gewindedrehen gibt der Postprozessor eine konstante Drehzahl (G97) aus.

**Repeat each depth**, unter „Passes“ (Durchgänge) standardmäßig ausgeschaltet, wiederholt jeden Schruppdurchgang mit derselben Tiefe, Flanke und Helixphase. Die Schlichtdurchgänge und die Leerschnitte am Gewindegrund werden damit nicht wiederholt. Die G32/G33-Ausgabe enthält diese wiederholten Durchgänge; die G76-Bearbeitungszyklen von Fanuc und Tormach PathPilot lehnen die Option ab, weil ihre Bearbeitungszyklen jede Schrupp-Schnitttiefe nur einmal schneiden.

Mit der Postprozessor-Option **G76** für Fanuc beschreiben das Schlichtaufmaß und die Anzahl der Leerschnitte die geprüften Durchgänge. Das metrische Standardgewinde schreibt jetzt `R0.4` statt `R0`, um einen zusätzlichen Durchgang auf voller Tiefe zu vermeiden. G32 bleibt die Standardausgabe. G76 lehnt eine wechselnde Zustellung, ein Gewinde mit nur einem Durchgang oder einen verdoppelten Flankenwinkel außerhalb von 0, 29, 30, 55, 60 oder 80 Grad ab. Ebenso lehnt es eine Zustellfolge mit gerundeten Wörtern ab, die nicht zur geprüften Anzahl der Durchgänge passen kann. Dies sind Softwareprüfungen; das Verhalten der Fanuc-Flankenzustellung mit G76 muss noch durch einen Lauf auf der CNC-Steuerung geprüft werden. Lesen Sie vor der Bearbeitung das Programm und bestätigen Sie den Bearbeitungszyklus der CNC-Steuerung.

Der Gewindekern lehnt eine Steigung, Tiefe oder Zustellung ab, die nicht endlich und positiv ist, sowie einen Vorschub oder Eintauchvorschub, der nicht endlich ist, und nennt den betreffenden Wert dabei namentlich. Er schreibt dafür keine Verfahrbewegungen.

**Häufige Ablehnungen:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (kein Gewinde zu drehen – im Fenster liegt kein Gewindegrund ... unter der Oberfläche der Stange: das Gewindedrehen schneidet ein MODELLIERTES Gewinde ...); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (eine ... breite Wendeschneidplatte passt nicht zu einer Steigung von ... – das V ist breiter als die Rille, die es schneiden soll ...); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (ein ... tiefes Gewinde auf einer Stange, deren Radius an der Gewindespitze ... beträgt, reicht über die Achse hinaus ...); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (bei einem ... tiefen Gewinde, das innerhalb seiner eigenen Toleranz ... liegt, lässt sich der Gewindegrund nicht von der Gewindespitze unterscheiden – Gewinde vertiefen oder Toleranz enger wählen); "the bar's axis stands ... degrees off the spindle ..." (die Achse der Stange weicht um ... Grad von der Arbeitsspindel ab ...); "the thread would run more than ... turns ..." (das Gewinde hätte mehr als ... Windungen ...); "threading needs a positive pitch" (das Gewindedrehen braucht eine positive Steigung) (oder Tiefe oder Zustellung).

## Fase

<!-- catalog:examples:start -->
**Beispielfälle**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Seitenansicht eines Durchgangs beim Drehen über eine modellierte Fase.](../../../operation-paths.svg#Chamfering)

**Zweck:** eine Fase, die das Modell bereits hat, unter einem angegebenen Winkel mit einer Wendeschneidplatte zum Drehen abfahren. Wählen Sie diesen Arbeitsgang statt „Kontur schlichten“, um einen einzelnen modellierten Kegel für sich allein innerhalb eines schmalen Fensters zu schneiden (ein Schnitt nur dort).

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe Z) / Top of Part Z (Oberkante Teil Z) / Bottom of Part Z (Unterkante Teil Z) | 25 über Rohteil-Oberkante / Modelloberkante / Modellunterkante |
| Durchgänge | Tolerance (Toleranz) | 0.05 |
| Durchgänge | Angle from cylinder (Winkel zum Zylinder) | 45° |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) | 1200 / 300 |

**Häufige Ablehnungen:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (das Modell ist in diesem Fenster keine ...-Grad-Fase – seine Außenhaut weicht an der Station ... um ... vom vorgegebenen Kegel ab; die Fläche modellieren oder das Fenster auf sie eingrenzen); "a chamfer of ... degrees is a face - facing is its own kind" (eine Fase von ... Grad ist eine Planfläche – Plandrehen ist eine eigene Arbeitsgangart); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (eine Fase von ... Grad ist ein Zylinder – diese Arbeitsgangart kennt nur einen Kegel ...).

## Kegel

<!-- catalog:examples:start -->
**Beispielfälle**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Seitenansicht eines Durchgangs beim Drehen entlang eines modellierten Kegels.](../../../operation-paths.svg#TaperTurning)

**Zweck:** einen modellierten Kegel zwischen zwei angegebenen Durchmessern mit einer Wendeschneidplatte zum Drehen abfahren.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe Z) / Top of Part Z (Oberkante Teil Z) / Bottom of Part Z (Unterkante Teil Z) | 25 über Rohteil-Oberkante / Modelloberkante / Modellunterkante |
| Durchgänge | Tolerance (Toleranz) | 0.05 |
| Durchgänge | Bottom Diameter (unterer Durchmesser) / Top Diameter (oberer Durchmesser) | 20 / 16 |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) | 1200 / 300 |

Die Durchmesser sind eine Zusage, die das Modell innerhalb der Toleranz einhalten muss.

**Häufige Ablehnungen:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (das Modell ist nicht der vorgegebene Kegel – seine Außenhaut weicht an der Station ... um ... von der Kegellinie ab; die Stange bis nahe an die Kegellinie schruppen oder den Kegel als Kontur in das Modell einarbeiten); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (ein Durchmesser von ... ist kein Maß – die Enden des Kegels liegen auf der Achse oder ...); "a taper that stands on the axis at both ends is a line, not a part ..." (ein Kegel, der an beiden Enden auf der Achse liegt, ist eine Linie, kein Teil ...).

## Mehrfachdurchgang

<!-- catalog:examples:start -->
**Beispielfälle**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Seitenansicht von Schrupp- und Schlichtdurchgängen entlang einer gedrehten Kontur.](../../../operation-paths.svg#MultiPassTurning)

**Zweck:** die Außenkontur in einem Arbeitsgang schruppen und schlichten: die Stufenfolge von „Kontur schruppen“, danach Schlichtfahrten, die das Aufmaß unter sich aufteilen. Wählen Sie diesen Arbeitsgang statt des Paars aus „Kontur schruppen“ und „Kontur schlichten“, wenn ein Werkzeug beides erledigt.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe Z) / Top of Part Z (Oberkante Teil Z) / Bottom of Part Z (Unterkante Teil Z) | 25 über Rohteil-Oberkante / Modelloberkante / Modellunterkante |
| Durchgänge | Tolerance (Toleranz) | 0.05 |
| Durchgänge | Stepdown (Schnitttiefe) | 0.5 |
| Durchgänge | Stock to leave (Aufmaß) | 0.25 |
| Durchgänge | Finishing passes (Schlichtdurchgänge) | 3 |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) | 1200 / 300 |

**Häufige Ablehnungen:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (Drehen mit Mehrfachdurchgang ohne Schlichtfahrt lässt das Rohteilmaterial stehen – die Kontur gehört dem Schlichten); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (... Schlichtfahrten sind eine Polierfolge, kein Programm zum Drehen – diese Arbeitsgangart begrenzt die Stufenfolgen auf vierundsechzig); die Ablehnungen zu Schnitttiefe und Aufmaß von „Kontur schruppen“.

## Formdrehen

<!-- catalog:examples:start -->
**Beispielfälle**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Seitenansicht eines Formwerkzeugs beim Eintauchen in einen gekrümmten Einstich.](../../../operation-paths.svg#FormTurning)

**Wofür:** Einstechen einer modellierten Form (eines rotationssymmetrischen Einstichs mit gekrümmter Bodenfläche) mit einem Formmeißel, dessen angeschliffene Wölbung zu ihr passt. Wählen Sie diesen Arbeitsgang anstelle von Groove Rough, wenn die Bodenfläche ein Kreisbogen ist, den der Formmeißel an seiner Schneide trägt.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe Z) / Top of Part Z (Oberkante Teil Z) / Bottom of Part Z (Unterkante Teil Z) | 25 über Rohteil-Oberkante / Modelloberkante / Modellunterkante |
| Durchgänge | Tolerance (Toleranz) | 0.05 |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) | 1200 / 300 |

Es ist keine Tiefe einzustellen: Das Modell gibt sie vor, und die Wölbung kommt vom Werkzeug.

**Häufige Ablehnungen:** "nothing to form - no surface stands ... down from the bar in this window ..." (nichts zu formen – in diesem Fenster liegt keine Fläche ... unter der Oberfläche der Stange ...); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (eine Wölbung mit dem Radius ... ist gar kein Bogen – eine ebene Bodenfläche ist Sache einer breiten Schneide ...); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (ein ... breites Band ist über die Reichweite seiner eigenen ... Wölbung hinaus geschliffen ... schmaler schleifen oder flacher wölben); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (das Fenster enthält ... Formflächen – mehr, als dieser Kernel in einem Arbeitsgang programmiert; teilen Sie das Fenster); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (die Wölbung, die in das Tal an der Station ... passt, liegt auf der Achse oder reicht über sie hinaus – das ist eine Bohrung, und Bohrungen sind Sache des Ausdrehens).

## Aufbohren

<!-- catalog:examples:start -->
**Beispielfälle**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Seitenansicht einer Bohrstange, die der Wand einer vorhandenen Bohrung folgt.](../../../operation-paths.svg#BoringTurning)

**Wofür:** Drehen der Innenwand einer Bohrung, die das Bauteil bereits hat, mit einer Bohrstange, die mit ihrer Schneidenecke an der Wand entlangfährt. Wählen Sie diesen Arbeitsgang für einen Innendurchmesser, den das Modell hat; wo das Modell auf der Achse ein massiver Volumenkörper ist, lehnt er ab, denn beim Ausdrehen wird nicht wie mit einem Bohrer gebohrt.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Clearance Z (Sicherheitshöhe Z) / Top of Part Z (Oberkante Teil Z) / Bottom of Part Z (Unterkante Teil Z) | 25 über Rohteil-Oberkante / Modelloberkante / Modellunterkante |
| Durchgänge | Tolerance (Toleranz) | 0.05 |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) | 1200 / 300 |

Das Maß, das die Bohrung einhält, ergibt sich aus dem Eckenradius der Bohrstange, der am Werkzeug eingestellt wird.

**Häufige Ablehnungen:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (nichts auszudrehen – im Fenster liegt kein offener Hohlraum einer Bohrung: an der Station ... ist die Achse massives Metall, und ins Volle zu bohren ist nicht Aufgabe dieses Arbeitsgangs); "the window's bottom stands within the nose's reach of the hole's floor ..." (die Unterkante des Fensters liegt so nah an der Bodenfläche der Bohrung, dass die Schneidenecke sie erreicht ...); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (die Oberkante des Fensters liegt so nah an einer Deckfläche, dass die Schneidenecke sie erreicht ... senken Sie das obere Z auf höchstens ... ab); "nothing to bore - the window holds no wall off the axis" (nichts auszudrehen – das Fenster enthält keine Wand abseits der Achse).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
