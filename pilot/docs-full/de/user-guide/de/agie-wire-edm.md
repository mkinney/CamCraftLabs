> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Einen Auftrag für die Agie Classic Cut 2S mit dem Postprozessor ausgeben

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

CamCraft schreibt die Nennkontur, das Ressourcenmanifest und das Piece-Skript direkt. Der Auftrag beginnt mit null Erosionsschritten. Er fordert Kaltarbeitsstahl (Werkstoff 0001), Berco-Cut-Drahtelektrode mit 0.25 mm und eine angestrebte Oberflächengüte von Ra 0.30 µm an. Prüfen Sie die wirksame Arbeitstechnologie an der installierten CNC-Steuerung, bevor Sie Schnitte zuweisen. Die CNC-Steuerung berechnet die Versätze und Nachschnitte. Die Vorschau der Drahtmitte in CamCraft verwendet einen repräsentativen Spalt von 0.005 mm für die Schlichtbearbeitung.

## Aus dem Drahterosion-Arbeitsbereich mit dem Postprozessor ausgeben

1. Binden Sie **AGIECUT Classic 2S (template)** als Maschine der Aufspannung ein. Öffnen Sie im Maschineneditor **EDM** und fügen Sie eine Bedingung mit der ID **AGIE_QN2**, der Rolle **rough**, dem Drahtdurchmesser **0.25 mm** und dem Vorschauspalt **0.005 mm** hinzu. Wenden Sie diese Änderung auf die eingebundene Maschine an. Wählen Sie in der Postprozessor-Auswahl **Agie Wire EDM (AgieVision)**.
2. Definieren Sie ein achsparalleles, rechteckiges Rohteil von höchstens 350 × 250 mm im Grundriss. Wählen Sie eine Rohteildicke von 15, 20, 40 oder 80 mm. Rohteil und Werkstück-Nullpunkt müssen zusammen in diese Spannweite passen. Prüfen Sie den installierten Werkstückbezug und den verfügbaren Verfahrweg der Achsen an der CNC-Steuerung (Agie Control). CamCraft lehnt Maschinenprofile mit einer angegebenen Verfahrwegbegrenzung in X oder Y ab, weil die Vorschau die vollständige in der CNC-Steuerung hinterlegte Werkzeugbahn nicht gegen diese Begrenzung prüfen kann. Legen Sie den ersten, nicht gedrehten Werkstück-Nullpunkt auf die Oberseite des Rohteils. Seine XY-Position bestimmt die Koordinaten des Auftrags.
3. Verwenden Sie ein modelliertes Werkstück und legen Sie eine **Wire Contour** an. Für zwei bis neun Stempel auf demselben Rohteil folgen Sie unten dem Abschnitt **Aufgefangene Stempel gruppieren**. Für eine Matrizenöffnung folgen Sie unten dem Abschnitt **Eine Matrizenöffnung wählen**. Für zwei Öffnungen in einer Platte folgen Sie unten dem Abschnitt **Zwei Matrizenöffnungen in einer Platte gruppieren**. Wählen Sie für einen Stempel das vollständige Stempelmodell. Verwenden Sie einen Stempel mit geraden Seiten, senkrechten Wänden und ebenen Enden an den Ebenen des Rohteils. Schräge Flächen werden unterstützt. Lassen Sie mindestens 0.4 mm Rohteil um das Nennpolygon. Spitze Ecken können mehr Rohteil erfordern: Der Postprozessor prüft an dieser Ecke außerdem den Schnittpunkt der beiden um den Versatz verschobenen Flächenlinien und die überstrichene Drahtelektrode. CamCraft prüft jede Ecke mit dem gemessenen Versatz beim Schruppen für die gewählte Rohteildicke. Der Rohteilrand enthält den Drahtradius von 0.125 mm. Einige einspringende Konturen werden unterstützt. Eine enge Innenecke schlägt fehl, wenn der Versatz beim Schruppen für die gewählte Rohteildicke am Nenneckpunkt mehr als 0.002 mm übrig lässt. Kurze Segmente und eng benachbarte Flächen schlagen fehl, wenn benachbarte Werkzeugbahnen beim Schruppen aufeinandertreffen könnten. Der Stempel muss eine gerade Außenfläche haben, bei der der Anfahrweg vollständig auf der Abfallseite bleiben kann. Zusätzliche Körper, gewählte Teilkonturen, Löcher und Stufen werden abgelehnt. Wählen Sie eine Drahtelektrode mit 0.25 mm und die Bedingung **AGIE_QN2**. Setzen Sie die Arbeitsebenen auf die Ober- und Unterseite des Rohteils und geben Sie an, wie der Stempel aufgefangen wird. Die Einstellung zum Auffangen bestätigt die Abstützung des Stempels, wenn er freikommt. Halten Sie die Drahtelektrode senkrecht. Konischschneiden, Vierachsbearbeitung, Ausbrennen, ausdrückliche Nachschnitte, Stege und Modelle von Spannvorrichtungen werden nicht unterstützt.
4. Setzen Sie den Mittelpunkt einer vorgebohrten Einfädelbohrung von 2 mm in den Abfall. Die gesamte Bohrung muss innerhalb des Rohteils liegen. Ermöglichen Sie eine senkrechte Annäherung an das Innere einer geraden Fläche mit mindestens 3 mm Anfahrweg und mindestens 3 mm gerader Fläche auf jeder Seite des Einstiegs. Erzeugen Sie den Arbeitsgang.
5. Öffnen Sie **Post**, wählen Sie **One program** und belassen Sie die allgemeinen Einstellungen des Postprozessors auf ihren Standardwerten. Stellen Sie unter **Wire EDM technology** **Separation cut length (mm)** auf **1.0** ein. Bei einer geschlossenen Kontur lässt der Wert Null die Trennung unbestimmt und sperrt den Postprozessor. Für einen offenen Abtrennschnitt siehe **Einen geraden offenen Abtrennschnitt mit dem Postprozessor ausgeben**. Diese Länge gilt für das Trennsegment, das die Agie Control erzeugt. Prüfen Sie dessen Lage, Nachschnitte und Reihenfolge beim Freischneiden in der Auftragsvorschau der CNC-Steuerung. Geben Sie den übergeordneten Ordner und einen neuen **Job folder name** wie `PUNCH40` ein. Verwenden Sie bis zu acht Großbuchstaben oder Ziffern, beginnend mit einem Buchstaben. Der Postprozessor veröffentlicht nach der Prüfung das gesamte Verzeichnis. Um einen früheren Auftrag zu behalten, geben Sie dem neuen einen anderen Namen.

### Eine Matrizenöffnung wählen

Verwenden Sie eine verbleibende Platte mit 20 mm Dicke, mit einem Durchgangsloch, ebenen Deckflächen und senkrechten Wänden. Andere Plattendicken werden abgelehnt: Die CNC-Steuerung hat den Bearbeitungszyklus für die Matrize nur bei 20 mm geprüft. Wählen Sie im Reiter **Geometry** von Wire Contour **Edges** und doppelklicken Sie auf eine Kante des oberen Randes der Öffnung, um den ganzen Rand zu übernehmen, oder wählen Sie die verbundenen Kanten mit Ctrl+Klick oder Shift+Klick einzeln nacheinander an. Setzen Sie die Drahtseite auf **Die** und setzen Sie **Freed piece captured**, wenn die Aufspannung den freigeschnittenen Butzen hält. CamCraft vergleicht den gewählten Rand mit der Öffnung über die volle Höhe der Platte. Eine nicht durchgehende Tasche, eine Außenkante oder ein unvollständiger Rand wird abgelehnt.

Die runden Ecken eines Volumenkörpers (ein STEP-Modell) werden als Bögen geschrieben. CamCraft liest jeden Bogen aus dem Netz des Modells zurück, so wie es die Wire Contour tut, und das ISO-Objekt enthält dieselben `G03`-Sätze wie eine Zeichnung der Öffnung. Dann gelten die Bedingungen der **Matrizenöffnung aus einer DXF-Kette aus Linien und Bögen**. Wenn die Bögen nicht geschrieben werden können, nutzt CamCraft die Facetten als gerade Wände, und eine Ablehnung nennt auch, warum die Bögen nicht geschrieben wurden.

Eine Öffnung aus geraden Wänden muss konvex sein. Die CNC-Steuerung legt den Versatz bei einer Matrize zur Innenseite der Öffnung, daher ist jede Ecke der Öffnung eine Innenecke der Platte. Jede Ecke schlägt fehl, wenn der Versatz beim Schruppen in der Zeile für 20 mm (0.245 mm) am Nenneckpunkt mehr als 0.002 mm übrig lässt. Eine Ecke mit senkrecht zueinander stehenden Seiten schlägt fehl. Die Facetten eines Netzes, wie an den facettierten Enden des Beispiels, bestehen die Prüfung, wenn sie lang genug sind, um ihre Schruppecken auseinanderzuhalten. Lassen Sie zwischen jeder Wand und dem Rohteilrand mindestens 0.4 mm Platte und Rohteil.

Setzen Sie die vollständige Einfädelbohrung von 2 mm in die Öffnung. CamCraft fährt in die nächstgelegene gerade Wand ein, die mindestens 3 mm Anfahrweg von der Bohrung und mindestens 3 mm gerade Wand auf jeder Seite des senkrechten Einstiegs hat. Der Einstiegspunkt bleibt mindestens 0.4 mm von jeder anderen Wand entfernt. Das ISO-Objekt listet die Nennöffnung gegen den Uhrzeigersinn ab dem Einstieg auf, und das Aufspannungsskript nennt die Matrizenseite (`c_die`).

### Zwei Matrizenöffnungen in einer Platte gruppieren

Verwenden Sie eine verbleibende Platte mit genau zwei Durchgangslöchern, einer Aufspannung, 20 mm Rohteil und derselben Drahtbedingung **AGIE_QN2** für beide Arbeitsgänge. Die Platte muss das einzige Modell sein, ohne platzierte Zeichnung. Legen Sie für jede Öffnung eine **Wire Contour** an. Wählen Sie den oberen Rand jeder Öffnung, geben Sie innerhalb dieser Öffnung eine eigene Einfädelbohrung an und bestätigen Sie das Auffangen des zugehörigen Butzens. Jede Öffnung muss die Regeln unter **Eine Matrizenöffnung wählen** oben erfüllen. Lassen Sie zwischen den beiden Schnittbereichen ein freies Band der Platte entlang X oder Y. Der Schnittbereich jedes Works umfasst die Öffnung, ihre Einfädelbohrung, den Anfahrweg von 3 mm, die entfernteste Ecke beim Schruppen und den Drahtradius von 0.125 mm. Erzeugen Sie beide Arbeitsgänge und geben Sie sie mit dem Postprozessor in einen neuen Auftragsordner aus, dessen Name höchstens sieben Zeichen hat. CamCraft lehnt einen Stempel und eine Matrize in einer Gruppe, dieselbe zweimal gewählte Öffnung, eine Platte mit anderer Anzahl von Öffnungen und AGIE_BERCO_RA035 ab.

Führen Sie das Originalbeispiel mit zwei Öffnungen im Projektstamm aus.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Der Ordner `DUODI20` enthält zwei ISO-Dateien, eine SBR und eine SBL. Das linke Work `CUT1` fädelt bei X−35.5 Y0 ein. Das rechte Work `CUT2` fädelt bei X24.5 Y0 ein. Beide Works nennen die Matrizenseite (`c_die`) und beziehen sich auf eine Qualität CCB030. Weisen Sie jedem Work die TECCUT-Zeile zu.

Bei der Offline-Prüfung an der CNC-Steuerung zeigte jedes Work nach TECCUT **Matrijs** und `CCB030[4]` mit Versätzen von 0.245, 0.155, 0.140 und 0.134 mm innerhalb seiner Öffnung. Die formale Prüfung meldete keine Fehler. Der Plot schnitt zuerst den Hauptdurchgang beider Öffnungen, dann die zwei Trennungen von 1 mm, dann die drei Nachschnitte von `CUT1` und die drei Nachschnitte von `CUT2`. Keine Schnittbewegung querte die Platte zwischen den Öffnungen. Stützen Sie beide Butzen ab, bevor die CNC-Steuerung den jeweiligen Trennabschnitt schneidet und der Butzen freikommt. Prüfen Sie jeden Versatz nach innen und das Freikommen beider Butzen in der Vorschau der CNC-Steuerung, bevor Sie den Auftrag ausführen.

<a id="qn2-offsets-by-stock-thickness"></a>

### QN2-Versätze nach Rohteildicke

Die CNC-Steuerung (Agie Control) hat diese Versätze der Drahtmitte an den geraden Außenflächen eines synthetischen rechteckigen Stempels berechnet. Alle Bemaßungen sind in Millimetern angegeben. Der AgieVision-Auftrag sendet Nenngeometrie. Die in der CNC-Steuerung hinterlegte Technologie wendet jeden Versatz an. Die Übersicht des Postprozessors nennt die Versätze der gewählten Dicke. Prüfen Sie sie in der CNC-Steuerung vor GRAFICHECK und FORMALCHECK.

| Rohteildicke | Schruppen | Nachschnitt 1 | Nachschnitt 2 | Nachschnitt 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Die Prüfung des Sicherheitsabstands rundet den Versatz beim Schruppen plus den Drahtradius auf das nächste Zehntel Millimeter auf. Für diese vier Dicken ergibt das 0.4 mm an einer geraden Fläche. An einer spitzen Ecke prüft der Postprozessor die Gehrung für diese Dicke gesondert. Andere Dicken werden abgelehnt. Sie benötigen eigene Messungen an der CNC-Steuerung.

### Ra 0.35 µm für einen 20-mm-Stempel anfordern

Für einen geschlossenen Polygon-Stempel aus 20 mm Kaltarbeitsstahl können Sie statt CCB030 die Qualität **CCB035** anfordern. Fügen Sie eine Bedingung der eingebundenen Maschine mit der ID **AGIE_BERCO_RA035**, der Rolle **rough**, dem Drahtdurchmesser **0.25 mm** und dem Vorschauspalt **0.005 mm** hinzu. Wählen Sie **AGIE_BERCO_RA035** im Bedingungsfeld von Wire Contour. Die Projektdatei behält die Auswahl. Der Auftrag fordert **Ra 0.35**, **Te 1.50** und **Tkm 1.00** an, wobei die Geschwindigkeitsoption (**Snelheid** an der CNC-Steuerung) gesetzt und die beiden anderen Optionen deaktiviert sind. Der Auftrag aktiviert keine Technologie: Nach dem Import zeigt das Work **CCB035[0]**. Alle anderen Dateien des Auftrags sind dieselben wie bei CCB030.

An der Offline-CNC-Steuerung zeigt der TECCUT-Kopf für diese Anforderung **TYPE:VS**, und TECCUT wählt die Technologie für Ra 0.35 **`estbca25nsn060b035020`** vor. Erkennen Sie die Technologie an diesem Namen. Die Zahl in der ersten TECCUT-Spalte ist ein Übereinstimmungsabstand, der sich mit der Anforderung ändert; sie ist keine Zeilennummer. Bei zugewiesener Technologie hat das Work **5 Durchgänge** (den Hauptschnitt und vier Nachschnitte) mit diesen Versätzen: **0.234, 0.189, 0.154, 0.139 und 0.129 mm**. Der letzte Nachschnitt läuft in Richtung des Hauptschnitts und endet an der Konturfläche. Weichen der Kopf, die vorgewählte Technologie, die Anzahl der Durchgänge oder die Versätze ab, halten Sie an und schneiden Sie nicht. Ra ist der angeforderte Wert; nur ein physischer Schnitt kann die Oberfläche messen.

CamCraft lehnt AGIE_BERCO_RA035 für andere Rohteildicken, eine Matrizenöffnung, einen offenen Abtrennschnitt, eine Stempelgruppe und einen DXF-Kreis oder ein DXF-Langloch ab. Es wird keine Datei geschrieben. Verwenden Sie für diese Aufträge AGIE_QN2.

Führen Sie `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` mit einem neuen Verzeichnis `FINE20` aus.

### Cobra Cut D 0.25 mm für einen 40-mm-Stempel anfordern

Für einen geschlossenen Polygon-Stempel aus 40 mm Kaltarbeitsstahl können Sie die Drahtelektrode Cobra Cut D 0.25 mm verwenden. Fügen Sie eine Bedingung der eingebundenen Maschine mit der Rolle **rough**, dem Drahtdurchmesser **0.25 mm** und dem Vorschauspalt **0.005 mm** hinzu und wählen Sie sie im Bedingungsfeld von Wire Contour aus. Jede Bedingung fordert ihren eigenen Qualitätsnamen an:

| Bedingung | Qualität | Anforderung | Durchgänge | Versätze in mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, drei Optionen deaktiviert | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, drei Optionen deaktiviert | 3 | 0.245, 0.165, 0.140 |

Piece und Work setzen beide die Drahtelektrode **Cobra Cut D 0.25**. Der Auftrag behält die Trennung von 1 mm bei. CamCraft verwendet den ersten Versatz der Qualität für seine Prüfungen des Sicherheitsabstands beim Schruppen. Die Versätze stammen aus zwei synthetischen Offline-Aufträgen. Es sind Bewegungswerte; nur ein physisches Bauteil kann die Oberfläche messen. Prüfen Sie, bevor Sie TECCUT zuweisen, dass die CNC-Steuerung Cobra Cut D 0.25, die angeforderte Qualität und die Anzahl der Durchgänge anzeigt. Weicht eines davon ab, halten Sie an und schneiden Sie nicht.

CamCraft lehnt AGIE_COBRA_RA030 und AGIE_COBRA_RA070 für andere Rohteildicken, eine Matrizenöffnung, einen offenen Abtrennschnitt, eine Stempelgruppe und einen DXF-Kreis oder ein DXF-Langloch ab. Es wird keine Datei geschrieben.

## Den synthetischen Stempel ausprobieren

Führen Sie im Projektstamm das mitgelieferte Skript mit einem lokalen Build der CamCraft-Desktop-CLI aus.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Das Skript importiert einen eigens erstellten rechteckigen Stempel von 40 × 20 × 20 mm, setzt ihn in ein Rohteil von 80 × 60 × 20 mm und legt den Einfädelpunkt bei X−30 Y0 fest. Sein Aufruf des Postprozessors wählt den Trennschnitt mit `options: {separationLengthMm: 1.0}`. Die Rohteiloberseite ist im Auftrag Z0. Das Verzeichnis `PUNCH40` enthält die Nennkontur in `PUNCH40.ISO`, ihre Importreferenz in `PUNCH40.SBR` und das Piece, den Startpunkt und die angeforderte Qualität in `PUNCH40.SBL`. Bereits vorhandene Ziele werden abgelehnt. Ändern Sie den Ausgabenamen des Skripts, um einen weiteren Auftrag zu erzeugen.

Für einen schrägen Einstieg führen Sie `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` mit einem neuen Ziel `POLY20` aus. Dieser fünfeckige Stempel hat eine schräge Einstiegsfläche im Verhältnis 3:4. Seine Einfädelbohrung bei X−20.5 Y6 nähert sich X−12.5 Y0 senkrecht zur Mitte dieser Fläche.

Führen Sie `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` für eine Einstiegsfläche im Verhältnis 7:10 aus. Der Auftrag `SLOPE20` behält die gebohrte Bohrung bei X−20.5 Y6 bei. Sein senkrechter Einstieg fällt zwischen ISO-Koordinaten mit fünf Dezimalstellen. CamCraft kann den Einstieg um bis zu 0.00001 mm zum Abfall hin verschieben und dabei den Anfahrweg, den Trennraum und den Sicherheitsabstand des Schruppdurchgangs erhalten. Beide Aufträge beginnen mit null Erosionsschritten, wie der rechteckige Auftrag.

Führen Sie `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` für eine einspringende Kerbe von 20 mm Breite und 1 mm Tiefe aus. Der Auftrag `NOTCH20` fährt bei X−20 Y0 von der Bohrung bei X−30 Y0 ein. Die Nennspitze der Kerbe liegt bei X0 Y9. Der Auftrag beginnt mit null Erosionsschritten, wie die anderen Aufträge.

Führen Sie `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` für eine Matrizenöffnung aus. Das Skript wählt den vollständigen oberen Rand einer Platte von 60 × 60 × 20 mm in einem Rohteil von 70 × 70 × 20 mm. Die Öffnung mit 38 Seiten hat gerade Wände bei X±12.5 und facettierte halbkreisförmige Enden. Der Auftrag `DIE20` fährt bei X−12.5 Y0 von der Bohrung bei X−5.5 Y0 in die Wand ein. Er beginnt mit null Erosionsschritten. Sein Aufspannungsskript ist das Aufspannungsskript des Stempels mit der Matrizenseite.

## Aufgefangene Stempel gruppieren

Verwenden Sie eine Aufspannung mit 20 mm Rohteil und zwei bis neun vollständig modellierten Stempeln. Legen Sie für jeden Stempel eine **Wire Contour** an. Wählen Sie das Stempelmodell, die Drahtseite **Punch** und für alle dasselbe Drahtwerkzeug und die Bedingung **AGIE_QN2**. Geben Sie jedem Arbeitsgang eine eigene Einfädelbohrung und bestätigen Sie das Auffangen für jeden Stempel einzeln. Jedes Modell muss der Stempel genau eines Arbeitsgangs sein. Ein weiteres Modell, eine platzierte Zeichnung, eine Matrizenöffnung, ein offener Abtrennschnitt oder ein zehnter Arbeitsgang wird abgelehnt.

Lassen Sie entlang X oder Y ein freies Band zwischen den vollständigen Schnittbereichen jedes Stempelpaars, auch bei zwei Stempeln, die im Programm nicht benachbart sind. Der Bereich jedes Stempels umfasst den Volumenkörper, die Einfädelbohrung, den Anfahrweg von 3 mm, die entfernteste Ecke beim Schruppen in der Zeile für 20 mm und den Drahtradius von 0.125 mm. CamCraft lehnt den Auftrag ab, wenn zwei Bereiche nicht getrennt sind, und die Meldung nennt die beiden Works. Diese Prüfung kann einige sichere verschachtelte oder diagonale Anordnungen ablehnen.

Wählen Sie einen neuen Auftragsnamen mit bis zu sieben Buchstaben und Ziffern. Der Postprozessor hängt für jedes ISO-Objekt eine Ziffer an den Namen an, zum Beispiel `PAIR201.ISO` und `PAIR202.ISO`. Die eine SBR listet alle ISO-Objekte auf, und die eine SBL hat eine Gruppe mit den Works `CUT1`, `CUT2` und so weiter in der Reihenfolge des Programms. Alle Works verwenden den Rohteil-Nullpunkt und die eine angeforderte Qualität. Jedes Work beginnt mit null Erosionsschritten. Weisen Sie jedem Work TECCUT zu. Prüfen Sie in der Vorschau der CNC-Steuerung die Reihenfolge von Kontur und Trennung sowie die Einfädelbohrung jedes Works. Die CNC-Steuerung kann die Durchgänge der Kontur aller Stempel abschließen, bevor sie deren Trennschnitte beginnt.

Führen Sie das Originalbeispiel im Stammverzeichnis des Repositorys aus:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Der linke rechteckige Stempel beginnt bei X-30 Y0. Der rechte fünfseitige Stempel beginnt bei X1 Y0. Kopieren Sie alle vier Dateien des Verzeichnisses `PAIR20` zusammen.

Das Beispiel mit drei Stempeln schreibt einen `TRIO20`-Auftrag mit fünf Dateien. Das Rasterbeispiel setzt neun rechteckige Stempel mit einer Teilung von 32 mm auf ein Rohteil von 120 × 100 × 20 mm und schreibt elf Dateien in das Verzeichnis `NINE20`. Jeder Stempel beginnt 13 mm links von seiner Mitte.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Einen geraden offenen Abtrennschnitt mit dem Postprozessor ausgeben

Verwenden Sie 20 mm Kaltarbeitsstahl, Berco Cut 0.25 mm und AGIE_QN2. Modellieren Sie den verbleibenden Volumenkörper als ein Prisma über die volle Höhe. Wählen Sie die gerade, zu X oder Y parallele Wandkante, die gegenüberliegende Flächen des rechteckigen Rohteils erreicht. Wählen Sie in **Geometry** **Left** oder **Right**, sodass die Schnittfuge beim Durchlaufen der gewählten Kette auf der Abfallseite liegt. Deaktivieren Sie **Start hole stated**. Der AgieVision-Postprozessor verlängert jedes Ende des Nennschnitts um 4 mm als Luftschnitt. Er verwendet an jedem Ende eine eigene senkrechte Annäherung.

Spannen Sie beide entstehenden Teile unabhängig voneinander. Halten Sie die Spannpratzen frei von der gesamten Werkzeugbahn der Drahtelektrode, den 4 mm langen Ausläufen und beiden Anfahrten von 3 mm. Der Schruppdurchgang trennt das Abfallstück ab, bevor drei weitere Nachschnitte folgen. Mit einem Auffänger allein kann sich das Abfallstück bewegen. Zentrieren Sie das Rohteil auf die Mitten der installierten Hübe in X und Y. Bestätigen Sie in **Passes** **Both pieces clamped through all passes** und **Stock centered in installed XY travel**. Der Postprozessor prüft die Luftschnitt-Ausläufe, die Anfahrpunkte, den Werkstück-Nullpunkt und den Hüllbereich der Drahtelektrode gegen den zentrierten Verfahrweg von 350 × 250 mm. Er verwendet den Versatz beim Schruppen der Zeile für 20 mm (0.245 mm) plus den Drahtradius von 0.125 mm. Verwenden Sie einen Auslauf-Sicherheitsabstand von höchstens 3.6 mm.

Wählen Sie **Agie Wire EDM (AgieVision)**, setzen Sie **Separation cut length (mm)** auf null und wählen Sie ein neues Ausgabeverzeichnis. Die Steuerung wechselt bei aufeinanderfolgenden Durchgängen die Fahrtrichtung quer über das Bauteil. Nach TECCUT liegen die vier Durchgänge der Zeile für 20 mm mit einem Versatz von 0.245, 0.155, 0.140 und 0.134 mm zum Abfall hin. Prüfen Sie vor der Bearbeitung die formale Prüfung und die geplotteten vier Schnittdurchgänge.

Führen Sie eines der beiden Originalbeispiele im Stammverzeichnis des Repositorys aus:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Die Beispiele wählen gegenüberliegende Seiten eines synthetischen Rohteils von 80 × 60 × 20 mm. Jedes schreibt einen AgieVision-Auftrag mit dem Namen `LOWER20` oder `UPPER20`. Jeder Auftrag beginnt mit null Erosionsschritten und ohne Trennschnitt. Der linke Auftrag hat die Seite `c_left`, der rechte Auftrag `c_right`. Der Einstiegspunkt `stp1` und der Werkzeugaustrittspunkt `stp2` liegen 4 mm hinter gegenüberliegenden Rohteilflächen und 3 mm zur Abfallseite der Linie. Weisen Sie an der CNC-Steuerung vor der formalen Prüfung die passende TECCUT-Zeile zu.

## Stempel aus einem DXF-Kreis oder DXF-Langloch

Legen Sie ein quaderförmiges Rohteil mit 20 mm Dicke an, importieren Sie eine DXF-Kontur und platzieren Sie sie auf der Oberseite des Rohteils. Legen Sie eine aufgefangene, senkrechte **Wire Contour** für einen Stempel an. Wählen Sie in **Geometry** die geschlossene Kette des Stempelumrisses. Die Kette muss ein DXF-`CIRCLE` sein oder ein Langloch aus zwei geraden Linien und zwei tangentialen, halbkreisförmigen `ARC`-Elementen mit demselben Radius. Die geraden Seiten müssen mindestens 6 mm lang sein. Andere Geometrie der Zeichnung muss vom Schnitt frei bleiben.

Der Generator und die Drahtregeln verwenden ein Polygon, das jeden echten Bogen auf 0.000025 mm einschließt. Das AgieVision-ISO-Objekt enthält die nominalen Bögen: `G03`-NC-Sätze mit den exakten Bogenmittelpunkten als inkrementelle `I`- und `J`-Werte. Die CNC-Steuerung wendet ihren eigenen Drahtversatz an. Das Aufspannungsskript ist das des modellierten Stempels.

Für den AgieVision-Auftrag gelten diese Grenzen:

- Das Langloch hat gerade Seiten parallel zu X oder Y. Setzen Sie die Einfädelbohrung mindestens 3 mm außerhalb einer geraden Seite, mit mindestens 3 mm dieser Seite auf jeder Seite des senkrechten Einstiegs.
- Der Kreis hat einen Radius von 6 bis 15 mm. Setzen Sie die Einfädelbohrung auf einen horizontalen oder vertikalen Radius, mindestens 3 mm hinter dem Kreis. Das ISO-Objekt beginnt an diesem Punkt des Kreises und hat zwei Halbkreise. Die CNC-Steuerung wendet die Trennung von 1 mm entlang des Kreises an.
- Die Mittelpunkte, der Radius und die Bogenenden müssen auf dem ISO-Raster mit fünf Dezimalstellen liegen.
- Das Rohteil muss hinter jedem Bogenextremum mindestens 0.4 mm haben, und die gesamte Bohrung muss innerhalb des Rohteils liegen. Die übrige Zeichnung muss außerhalb desselben Bereichs bleiben.

Matrizenöffnungen mit Bögen, andere Rohteilhöhen und Gruppen werden abgelehnt. Führen Sie die Originalbeispiele im Stammverzeichnis des Repositorys aus, jeweils mit einem neuen Ziel:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Der Auftrag `RACE20` hat ein Langloch mit R10, verschoben und um 90 Grad gedreht, mit den Mittelpunkten der Endbögen bei X−6 Y1 und X10 Y1. Der Auftrag `CIRCLE20` hat einen Kreis mit R10 und die Bohrung bei X−17 Y0. Der Auftrag `NORTH15` hat einen Kreis mit R15 und die Bohrung bei X0 Y22.

## Stempel aus einer konvexen DXF-Schleife aus tangentialen Linien und Bögen

Eine geschlossene DXF-Kette aus `LINE`- und `ARC`-Elementen, die kein Kreis und kein Langloch ist, kann ebenfalls ein Stempel sein. Wählen Sie die Kette wie bei einem Langloch. Es gelten diese Bedingungen:

- Jeder Übergang muss tangential sein, und die Schleife muss konvex sein: Jeder Bogen dreht sich gegen den Uhrzeigersinn um den Stempel, höchstens um 180 Grad. Die Bögen können unterschiedliche Radien von 0.5 bis 20 mm haben.
- Die Schleife hat mindestens eine gerade Seite und höchstens 128 Segmente.
- Mindestens eine gerade Seite ist parallel zu X oder Y. Setzen Sie die Einfädelbohrung mindestens 3 mm außerhalb dieser Seite, mit mindestens 3 mm dieser Seite auf jeder Seite des senkrechten Einstiegs. Die anderen Seiten können schräg sein.
- Alle Übergänge und Bogenmittelpunkte müssen auf dem ISO-Raster mit fünf Dezimalstellen liegen. Der Postprozessor prüft den exakten quadrierten Radius an beiden Enden jedes Bogens und die tangentiale Richtung an jedem Übergang in Rastereinheiten.
- Das Rohteil muss hinter jedem Extremum der Schleife mindestens 0.4 mm haben, und die gesamte Bohrung muss innerhalb des Rohteils liegen. Die übrige Zeichnung muss außerhalb desselben Bereichs bleiben.

Der Generator und die Drahtregeln verwenden ein Polygon mit bis zu 2,048 (zweitausendachtundvierzig) Eckpunkten, das jeden echten Bogen auf 0.000025 mm einschließt. Das AgieVision-ISO-Objekt behält jeden nominalen Endpunkt und Bogenmittelpunkt bei. Die CNC-Steuerung wendet ihren eigenen Drahtversatz auf jeden Bogen und jede Gerade an.

Führen Sie die Originalbeispiele im Stammverzeichnis des Repositorys aus, jeweils mit einem neuen Ziel:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Der Auftrag `ROUND20` hat vier Eckbögen mit wechselnden Radien von 6 und 4 mm und die Bohrung bei X0 Y−21. Der Auftrag `THREEARC` hat drei Bögen mit R5, die etwa 143.13, 126.87 und 90 Grad überstreichen, eine schräge gerade Seite und die Bohrung bei X12 Y−12.

## Matrizenöffnung aus einer DXF-Kette aus Linien und Bögen

Eine geschlossene DXF-Kette aus `LINE`- und `ARC`-Elementen kann eine Matrizenöffnung in einer 20-mm-Platte sein. Die Öffnung kann einspringend sein: Teile der Platte können in sie hineinragen. Setzen Sie die Drahtseite auf **Die**, wählen Sie die Kette wie bei einem Stempel, legen Sie die Einfädelbohrung in die Öffnung und setzen Sie **Freed piece captured**. Es gelten diese Bedingungen:

- Jeder Bogen schließt tangential an seine Nachbarn an. Nur zwei gerade Wände können an einer scharfen Ecke zusammentreffen.
- Eine scharfe Ecke, an der die Platte in die Öffnung hineinragt, wird akzeptiert: Die CNC-Steuerung führt die Drahtelektrode um sie herum. Eine scharfe Innenecke der Platte schlägt fehl, wenn der Versatz beim Schruppen (0.245 mm) am Eckpunkt mehr als 0.002 mm übrig lässt. Verwenden Sie dort eine Verrundung.
- Ein Bogen, der in der gegen den Uhrzeigersinn umlaufenden Öffnung gegen den Uhrzeigersinn dreht (eine Innenverrundung der Platte), muss einen Radius haben, der größer ist als der Versatz beim Schruppen von 0.245 mm. Die CNC-Steuerung lehnt einen kleineren Bogen nicht ab: Sie lässt diesen Bogen in jedem Durchgang aus, dessen Versatz größer ist, und führt an dieser Stelle einen Schnitt mit scharfer Ecke aus. CamCraft lehnt ihn ab. Alle Bögen haben Radien von 0.5 bis 20 mm.
- Nicht benachbarte Wände bleiben um mehr als zwei Versätze beim Schruppen plus die längste Ecke beim Schruppen voneinander entfernt, etwa 1 bis 1.2 mm.
- Mindestens eine gerade Wand ist parallel zu X oder Y. Setzen Sie die Bohrung mindestens 3 mm innerhalb dieser Wand, mit mindestens 3 mm der Wand auf jeder Seite des senkrechten Einstiegs. Die gesamte Bohrung von 2 mm ist mehr als 1 mm von jeder Wand entfernt, und der gerade Anfahrweg bleibt mehr als 0.4 mm von jeder anderen Wand entfernt. CamCraft fährt in die nächstgelegene solche Wand ein.
- Alle Übergänge und Bogenmittelpunkte müssen auf dem ISO-Raster mit fünf Dezimalstellen liegen, mit gleichen quadrierten Radien an beiden Enden jedes Bogens. Die CNC-Steuerung verschiebt den Mittelpunkt eines Bogens, dessen Radien sich geringfügig unterscheiden, und plottet keine Werkzeugbahn, wenn sie sich stärker unterscheiden.
- Lassen Sie zwischen jeder Wand und jedem Bogenextremum der Öffnung und dem Rohteilrand mindestens 0.4 mm Platte. Andere Geometrie der Zeichnung darf die Öffnung weder berühren noch in sie eindringen.

Das ISO-Objekt listet die Nennöffnung gegen den Uhrzeigersinn ab dem Einstieg mit `G01`-, `G02`- und `G03`-NC-Sätzen und inkrementellen Mittelpunkten `I`/`J` auf. Das Aufspannungsskript ist das Matrizen-Aufspannungsskript (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Der Auftrag `REENT20` hat Ecken mit R2, einen Zahn mit zwei scharfen Spitzen an der rechten Wand, eine Zunge mit einer Spitze mit Rundung R4 an der oberen Wand und die Bohrung bei X0 Y−7. Auf einer Offline-Kopie der Software der CNC-Steuerung wurde der Auftrag mit null Schritten importiert, übernahm die TECCUT-Zeile für 20 mm und bestand FORMALCHECK. Der Plot zeigte den Schruppdurchgang innerhalb der Öffnung, einen konzentrischen Bogen für jede Verrundung, eine Rundung an jeder Zahnspitze und die Trennung von 1 mm vor dem Einstieg.

## Den Auftrag in der CNC-Steuerung (Agie Control) öffnen

Behalten Sie alle Dateien des Auftragsverzeichnisses zusammen. Eine Stempelgruppe hat für jedes Work ein ISO-Objekt: Importieren Sie jedes davon. Öffnen Sie im Dateimanager der CNC-Steuerung **Imp/exp** und importieren Sie das ISO-Objekt in **ISO Sys**. Importieren Sie dann die SBL in **SBL Sys** und lassen Sie die passende SBR neben der SBL liegen. Wählen Sie in der Werkstückliste **New workpiece → Script Files**, wählen Sie die importierte SBL und bestätigen Sie mit **OK**.

Wählen Sie das neu angelegte Piece. Nach einem wiederholten Import kann ein früheres Piece seine Bearbeitungsschritte behalten. Gleichen Sie die ISO-Geometrie und die Einfädelbohrung des neuen Works mit der Aufspannung ab. Prüfen Sie, dass das neue Work **[0]** zeigt. An dieser Stelle sollte **FORMALCHECK** eine undefinierte Technologie melden.

1. Öffnen Sie am neuen Work **Work Details**. Prüfen Sie Stahl **0001**, Drahtelektrode **Berco Cut 0.25**, die gewählte Rohteilhöhe (**15**, **20**, **40** oder **80 mm** für einen Stempel, **20 mm** für eine Matrize) und die wirksame Arbeitsqualität. Die angeforderten Werte für **CCB030** sind **Ra 0.30**, **Te 1.50** und **Tkm 1.00**, bei drei deaktivierten Optionen. Für **CCB035** ist das angeforderte Ra **0.35**, und die Geschwindigkeitsoption ist gesetzt. Prüfen Sie die beiden Optionen, die die CNC-Steuerung anzeigt. Eine residente Qualität mit demselben Namen kann andere Werte enthalten.
2. Weicht ein sichtbarer Wert ab, wählen Sie mit **Quality → Define** an diesem Work die angeforderten Werte. Bestätigen Sie die wirksamen Einstellungen, bevor Sie fortfahren.
3. Öffnen Sie **Technology**, wählen Sie **TECCUT** und wählen Sie **Assign** in der passenden Zeile. Prüfen Sie die erzeugten Schritte. Die Versätze für Schruppen und Nachschnitte müssen mit der Zeile der gewählten Rohteildicke unter [QN2-Versätze nach Rohteildicke](#qn2-offsets-by-stock-thickness) übereinstimmen, in dieser Reihenfolge. Die Übersicht des Postprozessors nennt dieselben vier Versätze. Prüfen Sie für **CCB035** stattdessen den Namen der Technologie und die fünf Versätze unter **Ra 0.35 µm für einen 20-mm-Stempel anfordern**. Eine Matrizenplatte und ein offener Abtrennschnitt sind immer 20 mm dick, daher verwenden sie die Zeile für 20 mm. Für 20 mm Rohteil sind die Versätze **0.245, 0.155, 0.140 und 0.134 mm**.
4. Führen Sie **FORMALCHECK** aus. Prüfen Sie Fehler und Warnungen. Speichern Sie das Piece und führen Sie **GRAFICHECK** aus. Prüfen Sie den installierten XY-Bezug und Verfahrweg, die Anfahrt von der Bohrung und die Korrektur: außerhalb eines Stempels, innerhalb einer Matrizenöffnung. Prüfen Sie den Trennabschnitt von 1 mm, die Reihenfolge der Nachschnitte und die Abstützung beim Freikommen des Stempels oder des Butzens. CamCraft programmiert vor dem Trennschnitt keinen Halt für einen manuellen Eingriff.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28de%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=de&commit=485ba2026fa8702e87091060be95f53cab10e857) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28de%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=de&commit=485ba2026fa8702e87091060be95f53cab10e857).
