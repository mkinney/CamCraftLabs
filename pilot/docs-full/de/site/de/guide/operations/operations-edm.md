+++
title = "Draht- und Senkerosion"
description = "Die Arbeitsgänge Wire Contour (Drahtkontur), Sinker Burn und Sinker Side Burn: die benötigte EDM-Maschine und ihre Bedingungen, ihre Einstellungen und Vorgabewerte und die Ablehnungen, die Ihnen am ehesten begegnen."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Seite ist die Referenz für die EDM-Arten im Menüband [Arbeitsgänge](@/guide/operations/_index.md): **Wire Contour**, die einzige Art in der Gruppe **Wire EDM**, sowie **Sinker Burn** und **Sinker Side Burn** (Beschriftung **Side Burn**), die beiden Arten in der Gruppe **Sinker EDM**. Zu den Registerkarten selbst und dazu, was ein Klick auswählt, siehe jene Seite; was eine Ablehnung allgemein bedeutet, erfahren Sie unter [Eine Ablehnung lesen](@/guide/reference/refusals.md).

Längen sind in mm angegeben (in Zoll in einem Zoll-Dokument), Vorschübe in mm/min. Die Draht-Arten kommen zuerst; die Arten der Senkerosion folgen ab [Senkerosion](#sinker-edm).

Blau zeigt den Verfahrweg des Arbeitsgangs; gestricheltes Orange zeigt Anfahrt und Rückzug; Grau zeigt das Werkstück. Diese Schemazeichnungen sind keine erzeugten NC-Werkzeugbahnen und haben keinen Maßstab.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Drahterosion: die Maschine, der Draht und der Postprozessor

**Eine Maschine für die Drahterosion.** Wire Contour (Drahtkontur) benötigt eine Aufspannung, deren Maschinendatei die Art `wire_edm` deklariert. Die Bibliothek enthält die **Sodick ALC400G**; ihr Verfahrweg und ihre Grenze für das Konischschneiden sind angegeben. Außerdem liefert sie einen Beispiel-Startsatz mit: drei Bedingungen, Führungshöhen und automatisches Einfädeln (siehe **Bedingungen** unten). Mit den Beispielen lässt sich ein erster Arbeitsgang Wire Contour erzeugen und mit dem Postprozessor ausgeben. Es sind keine Werte von Sodick: Ersetzen Sie sie, bevor Sie schneiden. Für eine andere Maschine stellen Sie eine Datei mit deren eigenen Daten bereit (die Schlüssel stehen unter [Maschinentypen](@/guide/check-and-post/machines.md)). Die Gruppe **Wire EDM** im Menüband wird nur angezeigt, wenn eine solche Maschine montiert ist. Auf jeder anderen Maschine wird der Arbeitsgang abgelehnt ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), und eine Maschine für die Drahterosion nimmt ihrerseits keine andere Art an ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Kein Bibliothekswerkzeug.** Der Draht ist kein Werkzeug aus der Werkzeugbibliothek: Sein Durchmesser und der Arbeitsspalt stammen aus der EDM-**Bedingung** der Maschine, der einzigen Quelle für beides. Ein Arbeitsgang, der ein Werkzeug nennt, wird abgelehnt ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')").

**Bedingungen.** Die Maschinendatei führt ihre Bedingungen unter `edm.conditions` auf, jede mit einer `id` und, für einen Drahtschnitt, einem `gap` (pro Seite) und einem `wire_diameter`, entnommen aus dem Handbuch Ihrer Maschine. CamCraft liest nur diese beiden Zahlen; Leistung und Spülung bleiben Sache der CNC-Steuerung, die sie anhand der ID der Bedingung wählt.

Die Datei **Sodick ALC400G** liefert drei Beispielbedingungen für einen Draht von 0.25 mm mit: `C110` (Schruppen, Spalt 0.04 mm), `C120` (Nachschnitt, Spalt 0.02 mm) und `C130` (Schlichten, Spalt 0.01 mm). Jede trägt den Hinweis "EXAMPLE - not a Sodick figure". Die Datei gibt außerdem Beispiel-Führungshöhen an (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) sowie `edm.awt: true`, sodass der Sodick-Postprozessor T91 / T90 schreibt. So ersetzen Sie die Beispiele:

1. Kopieren Sie `sodick-alc400g.mch` und geben Sie der Kopie einen eigenen Modellnamen.
2. Schreiben Sie in `edm.conditions` eine Zeile für jede Bedingung aus der Tabelle Ihrer CNC-Steuerung: ihre C-Nummer als `id`, ihren Arbeitsspalt pro Seite als `gap` und ihren Draht als `wire_diameter`.
3. Löschen Sie die Beispielzeilen, die Ihre Tabelle nicht enthält.
4. Setzen Sie `edm.lower_guide_z` und `edm.upper_guide_z` auf Ihre Führungshöhen. Setzen Sie `edm.awt` auf `false`, wenn Ihre Maschine keine automatische Einfädeleinrichtung hat.
5. Montieren Sie die Kopie in der Aufspannung. Ein Arbeitsgang, der eine entfernte Beispiel-ID nennt, wird abgelehnt, und die Meldung nennt ihn beim Namen.

**Postprozessorlauf und Prüfungen.** Die integrierten Postprozessoren **Generic ISO Wire EDM** und **Sodick Wire EDM (Mark 21)** sind für Maschinen zur Drahterosion bestimmt. Ein benutzereigener `.cps`-Postprozessor kann `wireEdm = true` deklarieren; sein Manifest und die Maschinenunterstützung werden vor dem Postprozessorlauf geprüft. Siehe [Postprozessorlauf](@/guide/check-and-post/posting.md). EDM-Codes und -Bedingungen der Maschine müssen aus dem Handbuch der tatsächlichen CNC-Steuerung stammen. Das Programm prüft Schnittfuge, Kontur, Einfädelpunkt, den Plan zum Freischneiden des Stücks und angegebene Maschinengrenzen für den Draht. Simulate trägt bei Drahtarbeiten kein Rohteilmaterial ab: Die Drahtprüfungen beurteilen sie.

Der Sodick-Postprozessor unterstützt nur senkrechte 2-Achs-Schnitte. Er lehnt Konischschneiden, 4-Achs-Konturen, nicht unterstützte Bewegungen mit Winkelwörtern und steuerungsseitige G41/G42-Versätze über H-Register ab und nennt dabei den Namen des Arbeitsgangs. CamCraft prüft seine erzeugte Werkzeugbahn der Drahtmitte, nicht einen Versatz, der separat an der CNC-Steuerung gewählt wird. Versätze für den Nachschnitt auf derselben Werkzeugbahn werden nicht unterstützt. Wenn die Drahtmaschine im Maschineneditor ihren **Tank** (untergetaucht oder nicht untergetaucht) und **Flushing** (hoch oder niedrig) angibt, schreibt der Sodick-Postprozessor nach jedem Einfädeln T94 / T89 und T84 / T85 vor das Bedingungswort; fehlen diese Angaben, werden sie nicht programmiert, sondern müssen an der CNC-Steuerung eingestellt werden. Wörter für das Befüllen und Entleeren des Tanks, die Spülpumpe und den Drahtantrieb werden nie geschrieben. Die Sodick-Ausgabe ist an einer realen CNC-Steuerung noch nicht verifiziert.

<a id="wire-contour"></a>

## Draht-Kontur

<!-- catalog:examples:start -->
**Beispielfälle**

Noch kein Katalogfall.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Ansicht von oben auf den Verfahrweg des Drahtes von einer Startbohrung aus um eine Matrizenkontur.](../../../operation-paths.svg#WireContour)

**Zweck:** eine Kontur mit senkrechtem oder geneigtem Draht durch das Werkstück schneiden. Eine **Matrize** behält die Öffnung (der Draht läuft innerhalb der Kontur und der Ausfallkern fällt heraus); ein **Stempel** behält das Teil (der Draht läuft außerhalb davon). Der Schnitt beginnt an einer Startbohrung, führt gerade zur Werkzeugbahn, läuft einmal gegen den Uhrzeigersinn um die Kontur und führt auf demselben Weg wieder hinaus.

**Auswahl:** die eine geschlossene Kontur, die geschnitten werden soll, auf der Registerkarte Geometry. Ohne Auswahl wird die durchgehende Silhouette des Modells geschnitten, die dann ein einzelner Umriss sein muss. Ein offener Schnitt zum Trennen verwendet einen offenen Linienzug, der an beiden Enden die Rohteilkante erreicht, sowie die Seite **Left** oder **Right**. **Run-out clearance** gibt an, wie weit der Einfädelpunkt und der Auslauf über das Rohteil hinaus liegen.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Geometrie | Side (Seite) | Die (Matrize) - der Draht läuft innerhalb der Kontur; oder Punch (Stempel) - der Draht läuft außerhalb der Kontur |
| Geometrie | Startbohrung angegeben | aus |
| Geometrie | Start hole X / Start hole Y (Startbohrung) | 0 / 0 beim ersten Aktivieren |
| Geometrie | Sharp inside corners at the wire radius (scharfe Innenecken am Drahtradius) | standardmäßig aus |
| Geometrie | Taper angle (Kegelwinkel) | 0 Grad (senkrecht) |
| Geometrie | 4-axis (upper and lower profiles), also mit oberer und unterer Kontur | aus |
| Höhen | Top of workpiece (Oberseite des Werkstücks) | Modelloberseite |
| Höhen | Bottom of workpiece (Unterseite des Werkstücks) | Modellunterseite |
| Durchgänge | Bedingung | (keine gewählt) |

Es gibt keine Registerkarte für Anfahrweg und Abfahrweg (Lead in / Lead out) und keine Registerkarte für Vorschübe (Feeds): Der Anfahrweg ist die gerade Linie von der Startbohrung aus, und der Generator der CNC-Steuerung legt die Schnittrate anhand der Bedingung fest.

**Schnittfuge.** Die Werkzeugbahn ist die Drahtmitte: Sie liegt um Drahtradius + Arbeitsspalt neben der Kontur, auf der von Ihnen angegebenen Seite. Die Seite wird nie aus der Geometrie erraten. Die Hinweise zur erzeugten Werkzeugbahn nennen die Seite, den Versatz und seine beiden Summanden, die Schnittfugenbreite (das Doppelte des Versatzes) und die Startbohrung.

**Korrektur.** Wire Contour (Drahtkontur) hat einen Korrekturmodus: computer (Computer), control (CNC-Steuerung) oder wear (Verschleiß). Bei Computerkorrektur schreibt der Postprozessor die Werkzeugbahn der Drahtmitte. Bei Steuerungskorrektur schreibt ein Postprozessor, der sie unterstützt (der Sodick-LN2W-Postprozessor), die Kontur des Teils und lässt die CNC-Steuerung den Drahtversatz unter G41 / G42 anwenden. Die Drahtregeln beurteilen in jedem Modus weiterhin die Werkzeugbahn der Drahtmitte. Ein Postprozessor, der den Versatz der CNC-Steuerung nicht schreiben kann, lehnt ihn ab und nennt ihn dabei beim Namen.

**Reichweite der Führungen.** Ein Teil, dessen Nullpunkt an der Teilunterseite liegt, lässt sich mit dem Postprozessor ausgeben, wenn die untere Führung auf Z0 steht. Die Prüfung der Führungsreichweite wertet Rundungsfehler der Gleitkommarechnung nicht als Lücke, und ihre Meldungen geben nie "-0.000" aus.

**Startbohrung.** Geben Sie ihr X und Y ein; sie wird nicht im Ansichtsfenster ausgewählt. Bei einer Matrize ist es eine Bohrung im Ausfallkern, innerhalb der Kontur; bei einem Stempel ist es eine Bohrung oder die Rohteilkante außerhalb davon. In beiden Fällen muss sie um mehr als den Schnittfugenversatz von der Kontur entfernt liegen.

**Höhen.** Ein Durchgang durch das Werkstück. Die Kontur wird an der Oberseite gelesen, und die Werkzeugbahn wird auf der unteren Ebene programmiert; die Unterseite muss unterhalb der Oberseite liegen.

**Bedingung.** Die Liste Condition bietet die Bedingungen an, die die montierte Maschine angibt. Eine Bedingung, die die Maschine nicht mehr angibt, wird weiterhin als "... (not stated by the machine)" angezeigt, bis Sie eine andere auswählen.

**Durchgänge und Freischneiden des Stücks.** **Add skim** fügt nach dem Schnitt zum Schruppen einen Durchgang hinzu. Wählen Sie für jeden Nachschnitt die Bedingung, die Option zum Umkehren und die Reihenfolge in der Liste. Ändern Sie diese Reihenfolge mit den Schaltflächen zum Verschieben und Entfernen. Nachschnitte können nicht mit Konischschneiden, 4-Achs, Stegen oder Ausbrennen kombiniert werden. **Freed piece captured** gibt an, dass ein Auffänger, ein Magnet oder eine Haltevorrichtung der Maschine das freigeschnittene Stück festhält. Alternativ verlangt **Hold with tabs** eine ausdrücklich angegebene Anzahl, Breite, Positionen auf der Kontur und **Tab cut-off condition** (Bedingung zum Trennen der Stege). **Burn out the pocket (no core)** entfernt das Innere mit Versatzringen; **Wall clearance** muss mindestens so groß wie der Schnittfugenversatz sein. Ein unvollständiger Plan zum Freischneiden des Stücks wird abgelehnt.

**Closing overlap** (geschlossene Konturen) führt den Schnitt vor dem Abfahrweg um die angegebene Länge über seine Nahtstelle hinaus, sodass am Start keine Ansatzmarke zurückbleibt. Ein Nachschnitt erhält dieselbe Überlappung. Sie wird bei Stegen, bei einem offenen Zug und bei einer negativen Länge abgelehnt. Bei einem offenen Zug schneidet die Seite **Centre** einen Schlitz entlang der Linie des Zugs: Die Schnittfuge brennt beide Seiten ab, und keine Seite bleibt erhalten. Nachschnitte funktionieren auch bei offenen Zügen. Jeder Nachschnitt fährt am Startende des Zugs erneut aus dem Leerschnitt ein. Ein umgekehrter Nachschnitt auf einem offenen Zug wird abgelehnt, und die Meldung nennt ihn.

**Konischschneiden.** Ein positiver **Taper angle** weitet die Kontur von der oberen Ebene nach unten auf; ein negativer verengt sie. Die Maschine muss einen maximalen Kegelwinkel angeben. Ein Kegelwinkel ungleich null wird bei Apply abgelehnt, wenn `edm.max_taper_deg` fehlt, der Winkel diesen Wert überschreitet oder eine U/V-Maschine keine Führungsebenen hat. U/V-Maschinen verwenden ihre Führungsgeometrie. CNC-Steuerungen mit Winkelwort benötigen stattdessen eine ausdrückliche Richtung für positive Winkel und eine Eckenregel in `edm.taper_angle` sowie die Codes für das Konischschneiden. CamCraft bildet die Eckenregeln `mitre` und `cone` ab. Ein Anfahrweg nach der Regel cone, der auf eine Ecke trifft, wird abgelehnt; versetzen Sie die Startbohrung. Eine CNC-Steuerung mit Winkelwort kann keine unterschiedlichen oberen und unteren Konturen schneiden.

**4-Achs-Konturen.** Wählen Sie eine obere Kontur auf der oberen Ebene und eine untere Kontur auf der unteren Ebene. Wählen Sie die Paarbildung nach Bogenlänge oder **By sync points** und stellen Sie **Twist tolerance** ein. Synchronpaare können eingetippt oder mit **Pick sync points in the viewport** erfasst werden: Klicken Sie auf einen Eckpunkt der oberen Kontur, dann auf einen Eckpunkt der unteren Kontur. **Apply** speichert die Paare. Ein Fächer kann einen Endpunkt festhalten, während der andere eine Strecke durchläuft. Eine gekreuzte Reihenfolge der Paare, identische Mantellinien und eine nicht eindeutige volle Umdrehung an einem Endpunkt werden abgelehnt. Getrennte offene Züge werden nicht zu einer Kontur zusammengefügt; wählen Sie eine Fläche oder eine geschlossene Kantenkette.

Wo sich die beiden Konturen gegeneinander verdrehen, kann ein gerader Draht nicht in der Fläche zwischen ihnen liegen: Er steht um bis zu die Verdrehtoleranz davon ab. **Stand off** legt fest, wo. **Only where the surface twists** (Standard) schneidet jede gerade Strecke maßhaltig und lässt den Draht nur an der Verdrehung abstehen. **The same all round** lässt ihn an jeder Strecke so weit abstehen, wie es die ungünstigste Strecke erfordert. Eine Verdrehung, die mehr als die Toleranz erfordert, wird an der betreffenden Stelle abgelehnt.

**Prüftoleranz.** Die Prüfung vor dem Postprozessorlauf liest die Facetten des Modells. Die Facetten eines gelofteten Modells ragen um bis zu die Sehnentoleranz, mit der das Modell facettiert wurde, über seine wahre Oberfläche hinaus, sodass ein korrekter 4-Achs-Schnitt wie eine Konturverletzung von wenigen Mikrometern erscheinen kann. Geben Sie diese Toleranz als **Verify tolerance** des Schnitts an: Die Prüfung lässt die Schnittfuge dann genau um diesen Betrag und nicht weiter in die Facetten eindringen, und der Bericht nennt den tiefsten Wert, den sie durchgelassen hat. 0 (Standard) prüft die Facetten so, wie sie sind. Eine Konturverletzung wird immer mit dem tiefsten Wert in beliebiger Höhe abgelehnt, sodass Sie sehen können, ob die Toleranz des Modells ihn erklärt. Der Wert muss kleiner als der Versatz der Schnittfuge sein und darf höchstens 0.25 mm betragen.

Ein Schnitt mit einem **Taper angle** wird nach der vom Importer selbst zugesagten Sehnentoleranz von 0.005 mm beurteilt. Ein Modell, das mit verringerter Genauigkeit importiert wurde, weitet diese Toleranz nie auf: Ein grobes Modell macht die Prüfung strenger, nicht lockerer. Ein Modell, dessen Genauigkeit CamCraft nicht kennt (ein Projekt, das gespeichert wurde, bevor CamCraft die Genauigkeit des Netzes erfasst hat), wird mit einer Meldung abgelehnt, die das Modell nennt; importieren Sie es erneut, damit die Prüfung eine bekannte Genauigkeit hat.

**Innenecken.** Unter **Geometry** ist **Sharp inside corners at the wire radius** standardmäßig ausgeschaltet: Eine Ecke, ein Schlitz oder eine Engstelle, die die Schnittfuge nicht erreichen kann, wird abgelehnt. Schalten Sie die Option nur ein, wenn der Eckenradius, den der Draht selbst erzeugt, akzeptabel ist. Die Werkzeugbahn hält an einer scharfen Innenecke den Drahtradius + Arbeitsspalt ein, und ihre Hinweise nennen das größte ungeschnittene Restmaterial und dessen Position. Zum Beispiel hinterlässt ein Draht von 0.25 mm mit einem Arbeitsspalt von 0.02 mm einen Eckenradius von 0.145 mm. Diese Ausnahme lässt scharfe Ecken von 60 Grad oder mehr zu; sie lässt keine beliebig schmalen Schlitze oder spitzen Ecken zu. Eine Ablehnung mit dem Text "even with sharp inside corners stated" (auch bei angegebenen scharfen Innenecken) bedeutet, dass das verbleibende Material diesen Drahtradius + Spalt übersteigt. Öffnen Sie die Ecke auf mindestens 60 Grad, versehen Sie sie im Modell mit einer Rundung oder wählen Sie eine Technologie mit dünnerem Draht.

Der Hinweis nennt auch die schmalen Kerben: Eine flache Kerbe oder ein Schlitz, schmaler als das Doppelte von Drahtradius + Spalt, bleibt ungeschnitten, und der Hinweis gibt dies mit dieser Breite an. Bei Durchgängen als Nachschnitt nennt der Hinweis, was der letzte Durchgang übrig lässt, weil kein Durchgang näher an der Kontur liegt als der letzte; er endet mit "(after the last pass, skim N)" (nach dem letzten Durchgang, Nachschnitt N) und ersetzt den Hinweis des Durchgangs zum Schruppen.

<a id="agie-wire-edm-agievision"></a>

## Agie Drahterosion (AgieVision)

Montieren Sie die **AGIECUT Classic 2S (template)** und konfigurieren Sie sie für die installierte Maschine. Fügen Sie in den **EDM**-Einstellungen der Maschine die Bedingung `AGIE_QN2` zum Schruppen für Kaltarbeitsstahl (Werkstoff 0001) und Draht Berco Cut 0.25 mm hinzu. Stellen Sie den Vorschauspalt auf 0.005 mm ein. Verwenden Sie ein rechteckiges Rohteil innerhalb der XY-Spanne von 350 × 250 mm, mit dem ersten, nicht gedrehten Werkstücknullpunkt auf der Oberseite des Rohteils. Der Vorschauspalt positioniert den Draht in CamCraft. Die CNC-Steuerung berechnet den Versatz zur Nennkontur mit ihrer eigenen Technologie.

Erzeugen Sie eine vertikale **Wire Contour** und wählen Sie unter **Post** **Agie Drahterosion (AgieVision)** aus. Wählen Sie **One program** und ein neues Jobverzeichnis. Setzen Sie **Separation cut length (mm)** bei geschlossenen Schnitten auf 1.0 und bei einem offenen Abtrennschnitt auf 0. Der Job wird mit null Erosionsschritten geöffnet. Bewahren Sie seine ISO-, SBR- und SBL-Dateien zusammen auf. Überprüfen Sie die wirksame Qualität und weisen Sie an der CNC-Steuerung die passende TECCUT-Technologie zu. Prüfen Sie vor dem Schneiden in FORMALCHECK und GRAFICHECK den tatsächlichen Bezugspunkt, den Verfahrweg und die Versatzwerte des Drahts. Prüfen Sie bei geschlossenen Schnitten für jedes freigeschnittene Teil das Abtrennen und die Abstützung.

### Rohteildicke und Versatz bei QN2

Für einen modellierten Stempel akzeptiert QN2 die unten aufgeführten gemessenen Rohteildicken. Die Matrize, der gerade Abtrennschnitt, die Gruppe aus zwei Stempeln und der DXF-Stempel mit Bögen erfordern jeweils ein 20 mm dickes Rohteil. Die Maße in der Tabelle sind in Millimetern angegeben.

| Rohteildicke | Schruppen | Nachschnitt 1 | Nachschnitt 2 | Nachschnitt 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft prüft die Ecken mit dem gemessenen Versatz beim Schruppen für die gewählte Dicke. Der Randabstand an geraden Flächen schließt den Drahtradius ein und wird bei diesen Dicken auf 0.4 mm aufgerundet. Scharfe Außenecken können mehr Platz erfordern. Der Postprozessor lehnt Dicken außerhalb der Tabelle ab.

### Modellierter Stempel mit Innenecken

Verwenden Sie einen geschlossenen, vertikalen Volumenkörper mit ebenen Enden in den Ebenen des Rohteils. Wählen Sie den vollständigen Stempel aus und setzen Sie **Side** auf **Punch**. Bestätigen Sie **Freed piece captured**. Setzen Sie die vollständige Einfädelbohrung von 2 mm in den Abfall innerhalb des Rohteils. Der rechtwinklig auf die Fläche treffende Anfahrweg benötigt mindestens 3 mm ab der Bohrung und mindestens 3 mm gerade Fläche auf jeder Seite der Eintrittsstelle.

Eine nach innen gerichtete Kerbe kann akzeptiert werden, wenn der Versatz beim Schruppen jede Nennecke innerhalb von 0.002 mm erreicht. CamCraft prüft außerdem, ob jedes Segment genügend Platz für seine Eckverbindungen bietet und ob der Draht auf seinem Weg die nicht benachbarten Flächen nicht berührt. Eine zu enge Kerbe oder einen Stempel ohne freien Anfahrweg von einer Außenfläche lehnt CamCraft ab.

### Konvexes Durchgangsloch

Wählen Sie unter **Geometry** den gesamten oberen Rand eines konvexen Durchgangslochs in einer senkrechten 20-mm-Platte aus und setzen Sie **Side** auf **Die**. Bestätigen Sie **Freed piece captured**, wenn die Aufspannung den Abfallkern hält. CamCraft prüft den ausgewählten Rand gegen die Öffnung über die volle Höhe und lehnt die Bodenfläche einer Sacklochbohrung, einen unvollständigen Rand oder die Außenkante der Platte ab.

Setzen Sie die vollständige Einfädelbohrung von 2 mm in das Innere der Öffnung. Der Anfahrweg muss von innerhalb der Öffnung eine gerade Wand erreichen und an den anderen Wänden frei vorbeiführen. CamCraft prüft die verbleibende Platte und die Erreichbarkeit der Ecken mit dem Versatz von 0.245 mm beim Schruppen. Eine Ecke mit senkrecht zueinander stehenden Seiten besteht die Prüfung der Erreichbarkeit nicht. Der Job gibt die Matrizenseite an, daher legt die CNC-Steuerung den Versatz in die Öffnung.

### Gerader offener Abtrennschnitt

Wählen Sie unter **Geometry** eine gerade, zu X oder Y parallele Kante des verbleibenden Volumenkörpers mit voller Höhe aus, die bis zu gegenüberliegenden Flächen des 20 mm dicken Rohteils reicht. Wählen Sie **Left** oder **Right**, um die Schnittfuge auf die Abfallseite zu legen, und deaktivieren Sie **Start hole stated**. Stellen Sie **Run-out clearance** auf höchstens 3.6 mm ein.

Bestätigen Sie unter **Passes** **Both pieces clamped through all passes** und **Stock centered in installed XY travel**. Der Postprozessor verlängert den Schnitt an jedem Ende um 4 mm in den Leerschnitt und setzt getrennte Eintritts- und Austrittspunkte 3 mm in Richtung Abfallseite. Er prüft die Ecken des Rohteils und den Verfahrweg mit dem Versatz beim Schruppen und dem Drahtradius. Die Einrichtung speichert die gewählte Seite und zwei Endpunkte im Leerschnitt, mit einer Abtrennung von null.

### Zwei Stempel in einem Job

Verwenden Sie zwei Arbeitsgänge **Wire Contour** auf demselben 20 mm dicken Rohteil und in derselben Einrichtung. Wählen Sie für jeden Arbeitsgang einen anderen vollständigen Stempel aus. Verwenden Sie denselben Draht und dieselbe Technologie QN2. Geben Sie für jeden Stempel die Einfädelbohrung an und bestätigen Sie das Auffangen. Zwischen den Schnittbereichen muss entlang X oder Y ein eindeutiger Abstand bestehen. Jeder Bereich umfasst den Stempel, seine Bohrung und seinen Anfahrweg, die am weitesten entfernte Ecke beim Schruppen und den Drahtradius. CamCraft lehnt den gesamten Job ab, wenn sich die Bereiche entlang keiner der beiden Achsen trennen lassen.

Verwenden Sie einen Jobnamen aus höchstens sieben Großbuchstaben oder Ziffern, der mit einem Buchstaben beginnt. Der Job hat zwei ISO-Objekte, ein SBR und ein SBL. Weisen Sie an der CNC-Steuerung die Technologie zu und prüfen Sie die Reihenfolge des Freischneidens für jede Arbeit.

### DXF-Stempel als Kreis oder Langrund

Importieren Sie eine DXF-Datei, legen Sie sie auf die Oberseite des Rohteils und wählen Sie in **Geometry** eine geschlossene Kette für einen senkrechten **Punch**, dessen freigeschnittenes Teil gehalten wird. Verwenden Sie ein 20 mm dickes Rohteil und QN2. Ein Kreis benötigt einen Radius von 6 bis 15 mm und einen waagerechten oder senkrechten radialen Anfahrweg. Eine Rennbahnform benötigt zwei gleich große tangential anschließende Halbkreise und zwei gerade Seiten parallel zu X oder Y, jede mindestens 6 mm lang. Setzen Sie die Bohrung mindestens 3 mm von der Kontur entfernt und fahren Sie über eine gerade Seite in die Rennbahnform ein, mit mindestens 3 mm gerader Wand auf jeder Seite der Einfahrstelle.

Der Postprozessor verlangt Mittelpunkte, Radien und Endpunkte im ISO-Raster mit fünf Dezimalstellen. Er prüft, dass der Schruppschnitt den Rest der Zeichnung nicht berührt und innerhalb des Rohteils bleibt. Die Vorschau verwendet ein Polygon um die Bögen. Das ISO-Objekt für AgieVision schreibt nominelle `G03`-Bögen gegen den Uhrzeigersinn mit inkrementellen Mittelpunkten `I` und `J`.

### CCB035 für einen Stempel anfordern

Fügen Sie für einen geschlossenen polygonalen Stempel in 20 mm Stahl mit dem Draht Berco Cut 0.25 mm die Schruppbedingung `AGIE_BERCO_RA035` mit demselben Vorschauspalt von 0.005 mm hinzu und wählen Sie sie in **Passes** aus. Der Auftrag fordert **CCB035** mit Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm und aktivierter Geschwindigkeitsoption an. Er beginnt mit null Erosionsschritten. Andere Dicken, Matrizendurchbrüche, offene Trennschnitte, Stempelgruppen und Stempel aus DXF-Bögen werden mit dieser Bedingung abgelehnt.

Prüfen Sie vor dem Zuweisen der Technologie, dass TECCUT `TYPE:VS` anzeigt und `estbca25nsn060b035020` vorauswählt. Prüfen Sie die fünf Versätze in dieser Reihenfolge: 0.234, 0.189, 0.154, 0.139 und 0.129 mm. CamCraft verwendet den ersten Versatz für seine Prüfungen des Sicherheitsabstands beim Schruppen. Brechen Sie ab, wenn die Technologie oder die Versätze abweichen. Ra 0.35 µm ist eine angeforderte Oberflächengüte.

### Cobra Cut D 0.25 mm für einen 40-mm-Stempel anfordern

Fügen Sie für einen geschlossenen polygonalen Stempel in 40 mm Stahl mit dem Draht Cobra Cut D 0.25 mm die Schruppbedingung `AGIE_COBRA_RA030` (Qualität **CCD030**, Ra 0.30 µm, 4 Durchgänge) oder `AGIE_COBRA_RA070` (Qualität **CCD070**, Ra 0.70 µm, 3 Durchgänge) mit demselben Vorschauspalt von 0.005 mm hinzu. Sowohl das Teil (Piece) als auch die Bearbeitung (Work) legen den Cobra-Draht fest. Prüfen Sie die Versätze in dieser Reihenfolge: 0.250, 0.170, 0.145 und 0.135 mm für CCD030; 0.245, 0.165 und 0.140 mm für CCD070. Andere Dicken, Matrizendurchbrüche, offene Trennschnitte, Stempelgruppen und Stempel aus DXF-Bögen werden mit diesen Bedingungen abgelehnt.

### Nennmaßprüfung mit Classic Cut 2S

Verwenden Sie **Setup → Post → Agie nominal inspection**, um aus einem geschlossenen DXF-Durchbruch eine Prüfaufspannung zu erstellen. Verwenden Sie ein 10 mm dickes Referenz-Rohteil mit dem Werkstück-Nullpunkt in Z auf seiner Oberseite und ein Drahtwerkzeug mit 0.25 mm. Geben Sie den Mittelpunkt einer 3-mm-Einfädelbohrung an, die vollständig in den Durchbruch passt. Wählen Sie den gespeicherten Arbeitsgang und verwenden Sie **Export Agie inspection setup**.

Der AgieVision-Export enthält die Nenngeometrie und null Arbeitsschritte. Verwenden Sie ihn, um die Geometrie an der CNC-Steuerung zu prüfen. Die Befehle für CLI und MCP und die Prüfmeldungen der CNC-Steuerung finden Sie in der [Anleitung zum Prüfexport](@/guide/automate/mcp.md#agie-nominal-inspection).

## Ablehnungen bei der Drahtkontur

Bei **Apply** oder beim Erstellen, zur Bedingung:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (eine Drahtkontur benötigt eine Maschine für Drahterosion in ihrer Aufspannung – die EDM-Bedingungen der Maschine geben den Drahtdurchmesser und den Arbeitsspalt an);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (eine Drahtkontur nennt keine EDM-Bedingung) – wählen Sie eine auf der Registerkarte Passes; "it states none - add edm.conditions to the machine file" bedeutet, dass die Maschinendatei keine aufführt;
- "machine ... states no EDM condition \"...\" (it states ...)" – die ID steht nicht in der Maschinendatei;
- "machine ...: EDM condition \"...\" states no gap" (oder "no wire_diameter") – ergänzen Sie die fehlende Zahl in dieser Bedingung.

Bei **Generate**, zur Geometrie und zur Startbohrung (jede Meldung beginnt mit "wire contour:" (Drahtkontur)):

- "no profile to cut" (keine Kontur für einen Schnitt);
- Eine offene Kontur mit der Seite Die oder Punch: Verwenden Sie Left oder Right für einen unterstützten offenen Schnitt. Mehrere geschlossene Konturen benötigen getrennte Arbeitsgänge und Startpunkte.
- "the profile crosses itself - a wire path cannot cross its own kerf" (die Kontur kreuzt sich selbst – eine Werkzeugbahn des Drahts darf ihre eigene Schnittfuge nicht kreuzen);
- Eine Kontur ohne Fläche oder ein Hals, Schlitz oder eine Innenecke, die enger sind, als es die Schnittfuge zulässt: Korrigieren Sie die Kontur oder verwenden Sie eine Bedingung mit dünnerem Draht.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (keine Startbohrung angegeben – bei einer geschlossenen Kontur beginnt der Schnitt an einem Einfädelpunkt; der Draht kann nicht durch volles Material gefädelt werden) – aktivieren Sie **Start hole stated** und geben Sie X und Y an;
- Eine Startbohrung auf der Werkzeugbahn oder innerhalb ihres Versatzes um die Schnittfuge: Setzen Sie die Bohrung weiter von der Kontur weg. Bei einer Matrize wird innerhalb des Butzens eingefädelt; bei einem Stempel wird außerhalb des verbleibenden Teils eingefädelt.
- "the workpiece's bottom (...) does not stand below its top (...)" (die Unterseite des Werkstücks liegt nicht unterhalb seiner Oberseite).

Eine Meldung, die eine Stelle nennt, können Sie anklicken, um diese Stelle ins Bild zu holen. Zu anderen Meldungen siehe [Fehlerbehebung](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Senkerodieren

Eine Senkerodiermaschine (die-sink) erodiert eine Kavität, indem sie eine geformte Elektrode in Z nach unten in das Werkstück vorschiebt; die Fläche der Elektrode wird, um den Arbeitsspalt vergrößert, in das Bauteil abgebildet. CamCraft bietet zwei Arten des Senkerodierens: **Sinker Burn**, ein Eintauchen auf Tiefe (mit optionaler Orbitalbewegung an der Bodenfläche), und **Sinker Side Burn**, dasselbe Eintauchen, gefolgt von einer seitlichen Bewegung, die eine Wand nach außen versetzt.

**Eine Senkerodiermaschine.** Beide Arten benötigen eine Aufspannung, deren Maschinendatei die Art `sinker_edm` deklariert, und diese Datei muss eine Z-Achse angeben ("Z axis: required for a sinker EDM machine" (Z-Achse: für eine Senkerodiermaschine erforderlich)). Es wird keine Maschinendatei für das Senkerodieren mitgeliefert. Die Multifunktionsleistengruppe **Sinker EDM** erscheint nur, wenn eine solche Maschine eingebunden ist. Auf jeder anderen Maschine wird der Arbeitsgang abgelehnt ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first" (ein Arbeitsgang Sinker Burn ist Senkerodieren; binden Sie zuerst eine Senkerodiermaschine ein)), und eine Senkerodiermaschine übernimmt kein Fräsen, kein Drehen, kein Plasmaschneiden und keine Drahtbearbeitung.

**Die Elektrode ist ein Werkzeug aus der Bibliothek.** Anders als der Draht ist die Elektrode ein Werkzeug der Art **Sinker electrode** in der Werkzeugbibliothek. Ihre Fläche kann ein rechteckiger, scharfkantiger Block oder eine geschlossene, entlang Z extrudierte Kontur sein. Der MCP-Befehl `electrode_from_faces` leitet eine Elektrode aus Flächen der Kavität ab, auch bei abgerundeten Taschen, L-Formen und gedrehten Rechtecken. Verwenden Sie `list_features`, um die ebene Bodenfläche und jede plane senkrechte Wand zu bestimmen. Übergeben Sie diese Auswahl, ein `undersize` oder die ID einer Bedingung der Maschine (`condition`) (nicht beides), den `stub` der Werkzeugaufnahme und den Versatz `pickup`. Ein optionaler Radius `orbit` verkleinert außerdem die Kontur der Elektrode. Die Erodierprüfung wendet den Arbeitsspalt der Bedingung auf die abgeleitete Fläche an. Auf der Werkzeugseite:

| Werkzeugfeld | Bedeutung |
|---|---|
| Electrode X size (X-Maß der Elektrode) | das Maß der erodierenden Fläche entlang X |
| Electrode Y size (Y-Maß der Elektrode) | das Maß der erodierenden Fläche entlang Y |
| Flute length (Span-Nutlänge) | die Länge der Elektrode unterhalb der Werkzeugaufnahme: die größte Tiefe, die sie erodieren kann, ohne dass ihre Werkzeugaufnahme mit eintaucht |
| Shank length (Schaftlänge) | der Pickup-Versatz, von der oberen Fläche der Elektrode hinauf bis zum Pickup, von dem aus die CNC-Steuerung ihn misst |

Bei einer Elektrode aus einem Volumenkörper sind X und Y die Ausdehnungen der Kontur. Das Projekt und die Werkzeugbibliothek behalten diese Kontur; die Änderung eines Maßes ohne passende Kontur wird abgelehnt. Die Werkzeugvorschau bleibt rechteckig und zeigt daher nicht den tatsächlichen Querschnitt des Volumenkörpers.

Eine Elektrode dreht keine Arbeitsspindel, daher ist ihre Drehzahl 0 und sie hat keinen Eckenradius. Das Werkzeug wird abgelehnt, wenn es etwas anderes angibt:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (eine Elektrode zum Senkerodieren dreht keine Arbeitsspindel – ihre Drehzahl muss null sein);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (eine Elektrode zum Senkerodieren gibt ihr Y-Maß in der Breite an; ihr Durchmesser ist das X-Maß);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (die Fläche einer Elektrode zum Senkerodieren ist scharfkantig – ein Eckenradius wird nicht modelliert).

Ein Arbeitsgang zum Senkerodieren nimmt nur eine Elektrode zum Senkerodieren auf, und keine andere Art nimmt eine solche auf: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (keine Elektrode unter den Werkzeugen – ein Arbeitsgang Sinker Burn erodiert mit einer solchen; fügen Sie sie der Werkzeugbibliothek hinzu) oder "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (ein Arbeitsgang Sinker Burn erodiert mit einer Elektrode zum Senkerodieren).

**Bedingungen.** Die Maschinendatei führt ihre Bedingungen unter `edm.conditions` auf, wie bei der Drahterosion. Eine Bedingung zum Senkerodieren gibt ein `gap` an (den Arbeitsspalt je Seite, über 0 und höchstens 0.5 mm) und kann ein `undersize` angeben (das gewünschte Untermaß der Elektrode je Seite, höchstens 1 mm, nicht kleiner als der Spalt); sie gibt nie ein `wire_diameter` an ("wire_diameter is a wire field; this is a sinker EDM machine" (wire_diameter ist ein Feld für den Draht; dies ist eine Senkerodiermaschine)). Beim Erodieren wird nur der Spalt gelesen: Die Spitze der Elektrode hält in diesem Abstand über der zu erodierenden Bodenfläche an.

**Orbitalbewegungen.** Ein Sinker Burn kann an der Bodenfläche eine Orbitalbewegung ausführen. Die Maschinendatei gibt unter `edm.orbits` an, welche Muster ihre CNC-Steuerung anbietet (jeweils ein `kind` – `circular`, `vector` oder `planetary` – und das eigene `word` der CNC-Steuerung dafür), und unter `edm.max_orbit_radius` den größten zulässigen Radius der Orbitalbewegung. Keines von beiden wird vorausgesetzt: Eine Maschine, die keine Orbitalbewegungen aufführt, lässt keine zu, und eine, die keinen Höchstwert angibt, lässt ebenfalls keine zu.

**Postprozessorlauf.** Der Postprozessor "Sinker EDM (ISO)" ist für eine Senkerodiermaschine bestimmt, und er ist der einzige dafür: Jeder andere Postprozessor bricht mit "... does not serve ..., a sinker EDM machine" ab. Er schreibt die Bewegungswörter selbst und übernimmt jeden EDM-Code aus `edm.codes` der Maschinendatei: das Einheitenwort (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, optional `{f}`) und `end`. Fehlt in der Maschinendatei ein Code, bricht der Postprozessor ab und nennt den Code beim Namen. Er schreibt ein gerades Sinker Burn und achsparallele seitliche Vorschübe für ein Sinker Side Burn. Ein seitlicher Vorschub muss ein konstantes Z und eine positive Vorschubgeschwindigkeit beibehalten. Die Maschine muss `edm.codes.side` mit `{x}`, `{y}`, `{z}` und `{f}` bereitstellen. Eine seitliche Bewegung unterhalb der Auflösung des Programms wird abgelehnt. Eine Bedingung, die `edm.conditions` der Maschine nicht aufführt, und eine Orbitalbewegung (Orbit) werden abgelehnt, und die Meldung nennt sie beim Namen. Nicht an einer realen EDM-CNC-Steuerung erprobt.

**Verifikation.** Die Programmbewertung führt bei jeder Bewegung einen Schnitt in das Rohteil aus, und zwar mit der um den Arbeitsspalt vergrößerten Fläche der Elektrode. Eine Volumenkörper-Elektrode verwendet ihren tatsächlichen Umriss; eine rechteckige Elektrode verwendet ihren Quader. Die Ansicht des Rohteils zeichnet noch keine Senkelektrode und meldet das: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (die Rohteilansicht hat noch kein Atom für die Senkelektrode; die Programmbewertung mit dem Quader-Atom der Säulen-Engine beurteilt die Funkenerosion).

## Sinker Burn

<!-- catalog:examples:start -->
**Beispielfälle**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Seitenansicht einer Elektrode, die in eine Kavität eintaucht und sich zurückzieht.](../../../operation-paths.svg#SinkerBurn)

**Zweck:** eine Kavität in der Form der Fläche der Elektrode senkrecht in Z nach unten erodieren. Die Elektrode fährt mit Eilgangbewegungen zur Anfahrebene über dem Erodierpunkt, fährt im Vorschub bis zur Erodiertiefe (ihre Spitze einen Arbeitsspalt über der Bodenfläche der Erosion), führt dort optional eine Orbitalbewegung (Orbit) aus, um die Kavität seitlich zu erweitern, und fährt mit Eilgangbewegungen wieder nach oben. Wählen Sie diesen Arbeitsgang für eine Kavität, die wie eine Sacklochbohrung nicht durchgeht, für eine Rippe oder ein Detail, das ein Werkzeug zum Fräsen nicht erreicht; ein Arbeitsgang ist ein Eintauchen an einem Punkt.

**Auswahl:** Der Erodierpunkt wird als X und Y eingegeben; er ist der Mittelpunkt der Fläche der Elektrode. Für die Orbitalbewegung (Orbit) gibt es außerdem die optionalen Zeilen **Orbit start stated** und **Orbit exit stated** mit eingegebenen X- und Y-Koordinaten. Ein Sinker Side Burn hat die Zeilen **Side move start stated** und **Side move exit stated**. Dies sind eingegebene Punkte, keine Auswahl im Ansichtsfenster. Ein gerades Eintauchen ohne Orbitalbewegung nimmt keine Start- oder Austrittspunkte an.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Geometrie | Burn at X / Burn at Y (Erodieren bei X / Erodieren bei Y) | 0 / 0 |
| Geometrie | EDM-Bedingung | (leer) - die Bedingungs-ID der Maschine eingeben |
| Höhen | Approach plane (Anfahrebene) | die Sicherheitsebene des Entwurfs |
| Höhen | Work top (Werkstückoberseite) | Modelloberseite |
| Höhen | Cavity floor datum (Bezugsfläche an der Bodenfläche der Kavität) | Modellunterseite |
| Durchgänge | Depth from (Tiefe ab) | Work top (depth down) (Werkstückoberseite, Tiefe nach unten); oder Cavity floor (stand-off up) (Bodenfläche der Kavität, Abstand nach oben); oder Electrode tip (down from approach) (Spitze der Elektrode, von der Anfahrebene nach unten) |
| Durchgänge | Depth (Tiefe) | 5 mm |
| Durchgänge | Drehen | None (plain plunge) (keine, einfaches Eintauchen); oder Circular (kreisförmig), Vector (vektoriell), Planetary (planetär) |
| Durchgänge | Radius der Orbitalbewegung (Orbit) | 0.1 mm, wenn erstmals ein Muster gewählt wird |
| Durchgänge | Vectors (Vektoren; nur bei Vector) | 4, von 1 bis 72 |
| Durchgänge | Turns (Umläufe; nur bei Planetary) | 1, von 1 bis 20 |
| Feeds (Vorschübe) | Servo feed (Servovorschub) | 50 mm/min |

Es gibt keine Registerkarte Lead in / Lead out (Anfahrweg / Abfahrweg): Die Elektrode taucht senkrecht nach unten ein.

**Tiefe.** Die Tiefe wird von dem Bezug aus gemessen, den Sie wählen: von der Werkstückoberseite nach unten, von der Bezugsfläche an der Bodenfläche der Kavität nach oben (ein darüber verbleibender Abstand; 0 erodiert genau bis dorthin) oder von der Anfahrebene nach unten. Unabhängig von der Wahl darf die Bodenfläche der Erosion nicht unter die Bezugsfläche an der Bodenfläche der Kavität oder unter den tiefsten Punkt des Modells reichen, und sie muss unter der Werkstückoberseite liegen.

**Orbitalbewegung (Orbit).** Bei der kreisförmigen Orbitalbewegung wird an der Bodenfläche der Erosion einmal ein Kreis mit dem Radius der Orbitalbewegung abgefahren; bei der vektoriellen Orbitalbewegung fährt die Elektrode entlang der angegebenen Anzahl gleichmäßig verteilter Richtungen hinaus und zurück; bei der planetären Orbitalbewegung fährt sie in einer Spirale über die angegebene Anzahl von Umläufen nach außen und dann den Kreis. Jede Orbitalbewegung kehrt vor dem Rückzug zur Mitte zurück. Das Muster muss eines sein, das die Maschine aufführt, und der Radius muss innerhalb ihres Maximums liegen.

Die Hinweise zur erzeugten Werkzeugbahn nennen die Tiefe und den Bezug, die Bodenfläche der Erosion und das Z der Spitze, den Arbeitsspalt und die Bezugsfläche an der Bodenfläche der Kavität sowie Muster, Radius und Anzahl der Bewegungen der Orbitalbewegung (Orbit).

**Maßauslegung für Schruppen und Schlichten.** **Electrode pass** wählt Single electrode (Einzelelektrode), Rough (undersized) (Schruppen, mit Untermaß) oder Finish (to size) (Schlichten, auf Maß). Bei Rough und Finish wird außerdem **Finished cavity X/Y** angegeben. Das Untermaß der Bedingung legt die Größe der Elektrode fest. Die Maßprüfung berücksichtigt das Doppelte der Summe aus Arbeitsspalt und XY-Radius der Orbitalbewegung (Orbit). Ein Schruppen muss innerhalb der fertigen Kavität bleiben; ein Schlichten muss deren Maß erreichen. Der Abstand der Spitze zur Bodenfläche ist das Untermaß minus den Radius der Orbitalbewegung. Eine vektorielle Orbitalbewegung zum Schlichten braucht eine durch vier teilbare Anzahl von Richtungen, um alle vier Wände zu erreichen. Eine Orbitalbewegung, die zu viel erodiert oder beim Schlichten unter dem Maß bleibt, wird abgelehnt.

**Schichten und Verschleiß.** **Layer step** kann das Eintauchen in Schichten aufteilen. **Measured wear** und **Measured over** geben den Längenverlust über die erodierte Tiefe an. Beide Werte sind zusammen erforderlich. Der gemessene Verschleiß hat Vorrang vor der Rate der Bedingung; ohne beides wird ohne Korrektur erodiert. Die Hinweise zur Werkzeugbahn nennen die Rate, die Schichthöhe, die tiefste befohlene Spitzenposition und die verbleibende Länge der Elektrode. Die Korrektur unterliegt weiterhin den Prüfungen zur Bodenfläche und zur Länge der Elektrode.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Beispielfälle**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Seitenansicht einer Elektrode, die eintaucht, sich zu einer Wand hin bewegt und zurückkehrt.](../../../operation-paths.svg#SinkerSideBurn)

**Zweck:** nach dem Eintauchen eine Wand einer erodierten Kavität um einen kleinen Betrag nach außen versetzen. Die Elektrode taucht wie bei einem Sinker Burn ein, fährt dann im Vorschub entlang einer Achse um den angegebenen Betrag zur Seite, kehrt zur Mitte zurück und fährt mit Eilgangbewegungen nach oben. Wählen Sie diesen Arbeitsgang, um eine Seite einer Kavität mit einer mit Untermaß gefertigten Elektrode zu schlichten oder auf Maß zu bringen; für eine gleichmäßige Vergrößerung auf allen Seiten verwenden Sie stattdessen ein Sinker Burn mit Orbitalbewegung (Orbit).

Die Registerkarten Geometry, Heights und Feeds (Vorschübe) sowie **Depth from** und **Depth** unter Passes sind dieselben wie beim Sinker Burn, mit denselben Standardwerten. Anstelle der Orbitalbewegung (Orbit) enthält Passes:

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Durchgänge | Burn wall (Zu erodierende Wand) | +X-Wand; oder -X-Wand, +Y-Wand, -Y-Wand |
| Durchgänge | Wall moves by (Versatz der Wand) | 0.1 mm |
| Durchgänge | Electrode undersize (Untermaß der Elektrode) | 0.2 mm (je Seite) |

**Zulässiger Versatz.** Die Elektrode ist auf jeder Seite um ihr Untermaß kleiner als die fertige Kavität; der Arbeitsspalt nutzt bereits einen Teil davon. Die Wand darf daher höchstens um das Untermaß abzüglich des Arbeitsspalts der Bedingung versetzt werden. Eine größere Bewegung würde in das Bauteil einbrennen; sie wird abgelehnt, wobei die Meldung sie beim Namen nennt, und niemals für Sie gekürzt. Die vorgegebenen Zahlen sind ein Entwurf zum Bearbeiten, keine Werte für Ihre Maschine.

Die Hinweise zur erzeugten Werkzeugbahn nennen die Bewegung und ihre Wand, das Z der Erosion und das Z der Spitze, das Untermaß, den Arbeitsspalt und den verbleibenden zulässigen Versatz.

Side Burn bietet außerdem **Layer step**, **Measured wear** und **Measured over**. Nur der gemessene axiale Verschleiß wird berücksichtigt; die Verschleißrate der Bedingung allein bewirkt bei einem Side Burn keine Korrektur. Die seitliche Bewegung und die Rückkehr erfolgen an der zuletzt korrigierten Spitzenposition. Seitlicher Verschleiß verlängert die seitliche Bewegung nicht.

## Ablehnungen beim Senkerodieren

Bei **Apply** oder beim Erstellen, zu den Zahlenwerten eines Side Burn (jede Meldung beginnt mit "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (ein seitlicher Betrag von ... versetzt keine Wand; geben Sie einen positiven, endlichen Betrag an);
- "an electrode undersize of ... per side is not a finite, non-negative number" (ein Untermaß der Elektrode von ... je Seite ist keine endliche, nicht negative Zahl);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (eine seitliche Bewegung von ... in Richtung ... brennt in das Bauteil ein; sie überschreitet das Untermaß der Elektrode von ... je Seite);
- sobald eine Bedingung angegeben ist, auch die unten unter Generate aufgeführten Ablehnungen zu Bedingung und zulässigem Versatz.

Bei **Generate**, zur Maschine und zur Bedingung (die Meldungen des Side Burn nennen "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (ein Sinker Burn erodiert auf einer Senkerodiermaschine; die Maschine der Aufspannung ist eine ...);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (das Sinker Burn nennt keine EDM-Bedingung; nennen Sie eine der Bedingungen der Maschine, deren Arbeitsspalt die Position der Elektrode bestimmt): Geben Sie eine auf der Registerkarte Geometry ein;
- "machine ... states no EDM section, so no condition \"...\"" (die Maschine hat keinen EDM-Abschnitt und damit keine Bedingung): Fügen Sie der Maschinendatei einen Abschnitt `edm` mit `conditions` hinzu;
- "machine ... states no EDM condition \"...\"" (die Maschine gibt diese EDM-Bedingung nicht an): Die ID steht nicht in der Maschinendatei;
- "machine ...: EDM condition \"...\" states no gap" (die EDM-Bedingung gibt keinen Spalt an): Ergänzen Sie den Spalt in dieser Bedingung.

Zur Orbitalbewegung (Orbit; nur Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (die Maschine führt diese Orbitalbewegung nicht auf; erodieren Sie ohne Orbitalbewegung oder wählen Sie ein Muster, das die Maschine anbietet);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (die Maschine gibt keinen maximalen Radius für die Orbitalbewegung an; eine Orbitalbewegung kann nicht dagegen geprüft werden);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (der Radius der Orbitalbewegung überschreitet den maximalen Radius der Maschine für die Orbitalbewegung);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (eine Orbitalbewegung mit diesem Radius bewegt nichts; geben Sie einen positiven Radius an).

Zur Tiefe und zur Elektrode (jede Meldung beginnt mit "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (eine Tiefe von ... erodiert nichts; geben Sie eine positive Tiefe an);
- "the servo feed ... must be positive" (der Servovorschub muss positiv sein);
- "the cavity floor datum (...) stands above the work top (...)" (die Bezugsfläche an der Bodenfläche der Kavität liegt über der Werkstückoberseite);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (die Tiefe reicht unter die Bezugsfläche an der Bodenfläche der Kavität): Erodieren Sie weniger tief, oder setzen Sie den Bezug tiefer, wenn die Kavität tatsächlich tiefer ist;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (die Tiefe reicht unter die Bodenfläche des Modells);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (die Bodenfläche der Erosion dringt nicht in das Werkstück ein);
- "the approach plane Z ... must stand above the work top Z ..." (die Anfahrebene muss über der Werkstückoberseite liegen): Setzen Sie die Anfahrebene auf der Registerkarte Heights höher;
- Ein Arbeitsspalt, der so groß wie die Erodiertiefe ist: Erodieren Sie tiefer oder wählen Sie einen kleineren Spalt, damit die Elektrode in das Werkstück eindringt.
- Eine Erosion, die tiefer als die Länge der Elektrode ist: Verwenden Sie eine längere Elektrode oder erodieren Sie weniger tief, damit der Werkzeughalter über dem Werkstück bleibt.

Zum zulässigen Versatz des Side Burn (jede Meldung beginnt mit "sinker side burn:"):

- Ein Spalt, der größer ist als das Untermaß der Elektrode: Wählen Sie eine Bedingung, deren Spalt zum Untermaß passt.
- Eine Verschiebung, die größer ist als Untermaß minus Spalt: Verschieben Sie die Wand weniger oder verwenden Sie eine Elektrode mit größerem Untermaß.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (ein Sinker Side Burn verfährt entlang einer Achse und lässt keine Orbitalbewegung der Elektrode zu; für eine Orbitalbewegung verwenden Sie einen Sinker Burn).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
