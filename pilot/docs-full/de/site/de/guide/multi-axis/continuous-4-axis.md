+++
title = "Kontinuierlich 4-achsig: Arbeitsgänge mit Rundtisch"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow und Rotary Guided: Schlichtbearbeitung und Schruppbearbeitung auf einem Rundtisch."
weight = 3
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Bei der kontinuierlichen 4-Achs-Bearbeitung dreht sich der Rundtisch, während das Werkzeug im Schnitt ist. In CamCraft gehören dazu fünf **Rotary**-Arbeitsgänge: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow und Rotary Guided. Die ersten drei bearbeiten eine Rotationsform, etwa eine Welle oder einen Nockenrohling. Rotary Flow bearbeitet das Band zwischen ausgewählten Führungsketten; Rotary Guided fährt Durchgänge über die Länge des Bauteils, gelenkt durch ausgewählte Führungsketten. Ihre Einstellungen, Standardwerte und Ablehnungen stehen in der Referenz [Mehrachs-Arbeitsgänge](@/guide/multi-axis/operations-multiaxis.md); diese Seite behandelt, was die Referenz nicht behandelt: wie die Achse zur Maschine passt, Vorschub, Postprozessoren und ein durchgearbeitetes Rezept.

## Wie die Achse gefunden wird

Auf der Registerkarte Passes gibt **Rotation axis** die Achsrichtung des Arbeitsgangs an. Ohne eine Achse des Arbeitsgangs verwendet CamCraft die Linie des Rundtischs der eingerichteten Maschine durch den Werkstücknullpunkt. Ist keines von beiden angegeben, ermittelt CamCraft die Achse durch Anpassung an das Netz. Das Modell muss mit der so bestimmten Achse übereinstimmen. Eine Abweichung wird mit namentlicher Nennung abgelehnt.

Legen Sie den Werkstücknullpunkt auf die Mittellinie des Rundtischs. Bei einem Maschinentisch A um X verläuft die Achse entlang X. Der ausgegebene Buchstabe stammt von der eingerichteten Maschine: A bei der Doosan DNM, dem microARC 4 oder dem HRT210 und C bei `millturn.mch`. Die Maschinenprüfung bei der Ausgabe durch den Postprozessor beurteilt weiterhin Erreichbarkeit und Verfahrweg.

## Vorschub bei einer Drehtischbewegung

`tormach.cps` verwendet für simultane A-um-X-Bewegungen den zeitreziproken Vorschub (`G93`). Dessen Zeit ist die längere von zwei Zeiten: die Zeit, die das Werkzeug mit dem Vorschub des Arbeitsgangs für die ausgegebene Bahn braucht, und die Zeit, die A zum Drehen mit der Geschwindigkeit braucht, die die Maschinendatei angibt. Eine Bewegung, die nur A dreht, bleibt in `G94` mit F in Grad pro Minute. `G94` wird vor jeder Bewegung, die kein `G93`-Vorschub ist, und am Ende des Abschnitts wiederhergestellt. Die Maschinendatei muss die A-Geschwindigkeit (`max_normal_speed`) angeben, sonst verweigert der Postprozessor die Ausgabe. [Ihr erstes kontinuierliches 4-Achs-Programm](@/guide/getting-started/first-continuous-4axis-part.md) liest ein solches Programm Zeile für Zeile.

`haas.cps` verwendet für eine Achse A um X dasselbe Zeitgesetz, mit drei Unterschieden, die aus den Handbüchern von Haas stammen. Auch eine Bewegung, die nur A dreht, ist eine `G93`-Bewegung: In `G94` rechnet die CNC-Steuerung F über Setting 34 (den Teiledurchmesser) in eine A-Geschwindigkeit um, was der Postprozessor nicht sehen kann. Ein Eilgang, der A dreht, ist ein `G93 G1` mit dem höchsten angegebenen Linearvorschub der Maschine, kein `G0`: Im Eilgang kommen die Haas-Achsen zu unterschiedlichen Zeiten an. Das F-Wort ist höchstens 45000, das größte `G93`-F, das das Haas-NGC-Handbuch zulässt. Mit der Option **Use rotary brake codes** steht M11 vor der ersten `G93`-Bewegung und M10 nach dem `G94`.

Die anderen mitgelieferten Postprozessoren schreiben für eine Drehbewegung ein einfaches F-Wort ohne Umrechnung in zeitreziproken Vorschub oder in Grad pro Minute. Wo die Maschinendatei die Geschwindigkeit eines Drehtischs angibt, beurteilt die Maschinenprüfung die Bewegung danach, und `fanuc-lathe.cps` lehnt einen Eilgang der C-Achse ab, wenn die Maschine keine C-Geschwindigkeit angibt. Bei diesen Postprozessoren kann eine CNC-Steuerung, die für Simultanbewegungen zeitreziproken Vorschub verlangt, das ausgegebene Programm so nicht verwenden.

## Postprozessoren für kontinuierliche Drehtischbewegungen

Postprozessoren mit TCP-Ausgabe schreiben einen Drehtisch, der sich während des Schneidens ändert: `fanuc.cps` und `doosan-dnm.cps`. `tormach.cps` schreibt eine Achse A um X, die sich innerhalb eines Arbeitsgangs ändert, ohne TCP: Er dreht jeden Punkt selbst in das Koordinatensystem des Maschinentischs, zählt A über 360 hinaus weiter (PathPilot setzt A nicht zurück) und schreibt die Bewegungen, die A drehen, mit zeitreziprokem Vorschub (`G93`), begrenzt durch den Vorschub und die angegebene A-Geschwindigkeit der Maschine. Auch `haas.cps` gibt kontinuierliche A-um-X-Bewegungen ohne TCP aus, mit den oben genannten Vorschubregeln. Postprozessoren, die diese Betriebsart nicht unterstützen, lehnen sie ab. Siehe [Maschinen, Kinematik und TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Die Drehtisch-Arbeitsgänge führen eine radiale Feldprüfung auf Konturverletzungen durch: das Band des Fräsers gegen die angepasste Hülle, das Rohteil und das Bauteil. Wurde ein Netz gröber importiert als zugesagt, wird die Überschreitung vom Aufmaß abgezogen; reicht das nicht aus, wird der Arbeitsgang abgelehnt. Das Rohteil ist der Rohteil-Volumenkörper der Aufspannung.

## Stirnflächen und das Futter

Rotary Parallel führt das Schlichten des gesamten Modells aus, einschließlich seiner beiden Stirnflächen, bis hinunter zur Achse. Eine Stange auf einem Drehtisch wird an einem Ende gehalten. Endet das Modell dort, wo die Stange in das Futter weiterläuft, ist ein Durchgang auf dieser Stirnfläche ein Schnitt durch die Stange. Deshalb liest Rotary Parallel das Rohteil. Wo das Rohteil um mehr als einen Werkzeugdurchmesser über ein Ende des Modells hinausgeht, fährt die Kugelmitte nicht über dieses Ende hinaus: Die Stirnfläche bleibt stehen, und ein Hinweis am Arbeitsgang nennt das Ende. Wo das Rohteil mit dem Modell endet oder um höchstens einen Werkzeugdurchmesser darüber hinausgeht, wird die Stirnfläche bis zur Achse bearbeitet. Machen Sie das Rohteil so lang wie die reale Stange, damit CamCraft das vorhandene Material sieht, und prüfen Sie ein Programm mit einem Luftschnitt. Keine Einstellung ändert diese Regel.

Rotary Offset benötigt für jede schneidende Ebene zwei Umdrehungen des Drehtischs. Die mitgelieferte Datei für den microARC 4 gibt keine Verfahrweggrenze für A an und lässt fortlaufendes Zählen von A zu. Die frühere Ablehnung wegen des Verfahrwegs -360..360 gilt nicht mehr. Eine eigene Maschinendatei kann einen Verfahrweg für A angeben; der Postprozessor lehnt einen Zählerstand jenseits dieser Grenze ab. Dies prüft nicht die Einstellungen der CNC-Steuerung, die Kabel oder die Vorrichtungen einer realen Maschine.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Ein Drehtisch auf der rechten Seite des Maschinentischs

Die Schritt-für-Schritt-Anleitungen ([indexiert](@/guide/getting-started/first-4axis-part.md) und [kontinuierlich](@/guide/getting-started/first-continuous-4axis-part.md)) setzen das Futter an das -X-Ende: X0 liegt an der freien Stirnfläche der Stange, und die Stange verläuft nach -X. Ein microARC 4 kann auch auf der rechten Seite des Maschinentischs sitzen. Dann ist das Futter am +X-Ende, und die Stange verläuft von X0 nach +X. Was sich ändert:

1. **Maschinendatei.** Das Vorzeichen des `axis`-Vektors des Drehtischs ist der Drehrichtungssinn von A (`assets/machines/AGENTS.md`). Auf der rechten Seite ist die Einheit umgedreht aufgestellt, sodass ihre Enden vertauscht sind; ein positives A dreht das Teil daher andersherum um die Maschinenrichtung +X. Montieren Sie **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Das ist die Datei `tormach-770mx-microarc4.mch` für die linke Seite mit `"axis": [-1.0, 0.0, 0.0]` am Teil `arc4`. Der Tormach-Postprozessor kehrt für diese Datei das Vorzeichen seiner A-Wörter um: Ein Schwenken um 90 Grad wird als `G0 A-90` ausgegeben (abgesichert durch `a_reversed_a_vector_posts_the_angle_negated` in `crates/app/tests/tormach_fourth_axis.rs`). Entscheiden Sie nicht allein nach der Seite des Maschinentischs: Entscheiden Sie nach der MDI-Prüfung unten.
2. **Ausrichtung des Teils.** Legen Sie die freie Stirnfläche der Stange auf G54 X0 und das futterseitige Ende nach +X. Y0 und Z0 bleiben wie bisher auf der Mittellinie von A. Platzieren Sie das Modell und das Rohteil so, dass die Stange von X0 nach +X verläuft, so wie sie auf der Maschine liegt. Rotary Parallel lässt die futterseitige Stirnfläche des Modells, jetzt das +X-Ende, stehen, wenn das Rohteil um mehr als einen Werkzeugdurchmesser darüber hinausgeht; der Hinweis am Arbeitsgang nennt das Ende. Machen Sie das Rohteil so lang wie die reale Stange.
3. **Prüfen Sie den Drehsinn von A an der Maschine.** Führen Sie im MDI bei weit freigefahrenem Werkzeug `G0 A90` von A0 aus aus. Kommt die Seite, die zur Vorderseite der Maschine (-Y) zeigt, nach oben, verwenden Sie `tormach-770mx-microarc4.mch`. Kommt die Rückseite (+Y) nach oben, verwenden Sie die Datei für die rechte Seite. Führen Sie nach einer Änderung den Postprozessor erneut aus. Starten Sie das Programm nicht, bevor diese Prüfung bestanden ist.

**Was der Postprozessor ausgibt.** Das Teil der [Anleitung zur indexierten Bearbeitung](@/guide/getting-started/first-4axis-part.md), mit vertauschten Enden auf die rechte Seite gedreht und mit der Datei für die rechte Seite ausgegeben, ergibt das Programm der linken Seite mit geändertem Vorzeichen jedes X-, Y-, I- und J-Worts. Die Z-Wörter ändern sich nicht. Die A-Wörter der linken Seite sind `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Auf der rechten Seite sind sie gleich, aber für die Fläche unter der Stange wird `G0 A-180` ausgegeben. Das ist dieselbe Position wie A180, aber von A90 aus dreht der Drehtisch 270 Grad in die andere Richtung, nicht 90 Grad. Z steht vor jedem Teilen auf `G53 G0 Z0`. Der Test `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) sichert dies ab.

Diese Seite enthält noch keine Simulatorablesung für ein Programm der rechten Seite und keine für eine PathPilot-Einstellung, die A ebenfalls umkehrt. Wenn Sie eine solche Einstellung an der CNC-Steuerung setzen, wird A zweimal umgekehrt (einmal im Postprozessor, einmal in der CNC-Steuerung). Verwenden Sie daher nur eines von beiden und prüfen Sie es mit der MDI-Prüfung oben und einem Luftschnitt.

## Anleitung: Schlichtbearbeitung einer Welle auf einem A-Maschinentisch

1. Montieren Sie die Maschine Doosan DNM oder microARC 4 und ihren Postprozessor.
2. Importieren Sie die Welle mit ihrer Achse entlang X und legen Sie den Werkstücknullpunkt auf die Mittellinie des Drehtischs.
3. Fügen Sie **Rotary Offset** zum Schruppen hinzu: Stellen Sie die radiale **Stepdown** sowie die obere und die untere Station ein.
4. Fügen Sie **Rotary Parallel** mit dem Kugelwerkzeug hinzu, Cusp height 0.05, Voreilwinkel und seitliches Schwenken auf null.
5. Führen Sie beide aus und lesen Sie gegebenenfalls die Ablehnungen. Geben Sie das Programm mit dem Doosan-Postprozessor aus.

Um mit denselben Durchgängen zu schruppen, mit denen das Schlichten des Teils erfolgt, stellen Sie statt Rotary Offset eine **Stepdown (radial)** auf der Registerkarte Passes eines Rotary Parallel ein, mit einem **Stock to leave** für das Schlichten. Er schneidet seine Durchgänge dann in Ebenen, vom Außenradius des Rohteils bis hinunter zum Aufmaß, und überspringt die Bewegungen, die nur ein Luftschnitt wären. Führen Sie das Schlichten mit einem zweiten Rotary Parallel ohne Schnitttiefe aus. Siehe [Schnitttiefe bei Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Wählen Sie **Rotary Flow** in der Gruppe **Multi-axis** der Desktop-App oder erstellen Sie über MCP einen Arbeitsgang `rotary_flow`. Verwenden Sie als Werkzeug einen Kugelkopffräser und wählen Sie Führungsketten am Modell aus. Zwei Ketten begrenzen ein Band; drei oder mehr bearbeiten aufeinanderfolgende Bänder. Eine einzelne schraubenförmige Kette kann eine volle Umdrehung festlegen. Der Arbeitsgang prüft die überstrichene Kugel gegen das Teil. Seine Bedienelemente für die Achse, Einstellungen und Ablehnungen stehen in der [Referenz zu Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Um ein nicht rundes Teil (ein Oval, ein Teil mit Nocken, eine Schaufel) aus Stangenmaterial als Rohteil zu schruppen, stellen Sie auf der Registerkarte Passes eine **Stepdown (radial)** ein. Der Arbeitsgang schneidet dann dasselbe Muster in Ebenen, jede um eine Schnitttiefe innerhalb der darüberliegenden, vom Außenradius des Rohteils bis hinunter zum Aufmaß, und überspringt die Bewegungen, die nur ein Luftschnitt wären. Ein Band, das nicht das ganze Rohteil überdeckt, lässt neben sich eine Wand stehen, an die der Schaft auf einer tiefen Ebene stoßen kann: Die Simulation sperrt dann die Ausgabe durch den Postprozessor. Führen Sie anschließend das Schlichten mit einem zweiten Rotary Flow ohne Schnitttiefe aus. Siehe [Schnitttiefe bei Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Wählen Sie **Rotary Guided** in der Gruppe **Multi-axis** der Desktop-App, neben Rotary Flow, oder erstellen Sie über MCP einen Arbeitsgang `rotary_guided`. Verwenden Sie ein Kugelkopfwerkzeug und wählen Sie am Modell eine oder mehrere Führungsketten, etwa eine Kante einer Nut an einer verdrehten Stange. Jeder Durchgang verläuft in einer Richtung über die Länge des Bauteils und ist wie die Führungen gebogen: Die Führungen lenken die Durchgänge und begrenzen die Fläche nicht. Die Durchgänge überdecken das Bauteil rundum; ein **Axial window** auf der Registerkarte Passes setzt ihnen entlang der Achse eine axiale Grenze.

Ein Beispielablauf für eine Stange, deren Drall die Richtung wechselt:

1. Spannen Sie die Stange wie bei Rotary Parallel auf der A-Achse auf, mit einem runden Rohteil darüber.
2. Fügen Sie **Rotary Guided** mit einem Kugelwerkzeug hinzu (zum Beispiel eine Kugel mit 6 mm).
3. Wählen Sie auf der Registerkarte Geometry die Kantenketten einer Nut: Kanten, die in Richtung der Durchgänge entlang der Stange verlaufen, nicht die Endschleifen (diese verwendet Rotary Flow). Ctrl+Klick fügt jedes Teilstück der Nutkante hinzu, und die Auswahlfelder zeigen **Guide 1**. Wählen Sie eine zweite Kette für **Guide 2**, wo die erste entlang der Achse nicht hinreicht; Führungen mit Überlappung entlang der Achse müssen den gleichen Drall haben, sonst lehnt der Arbeitsgang sie ab und nennt sie beim Namen.
4. Stellen Sie **Cusp height** (oder ein angegebenes **Stepover**) ein und, um nur einen Teil der Länge zu bearbeiten, das **Axial window**.
5. Generieren Sie die Werkzeugbahn. Die Hinweise nennen die Stelle, an der der Drall die Richtung wechselt; dort kehrt die A-Achse um. Geben Sie das Programm mit dem Tormach-PathPilot-Postprozessor aus: Diesen Postprozessor schreiben das Referenzprogramm dieser Arbeitsgangart und der Katalogfall fest.

Um die Stange vor dem Schlichten mit denselben Durchgängen zu schruppen, stellen Sie auf der Registerkarte Passes eines ersten Rotary Guided eine **Stepdown (radial)** ein, mit einem **Stock to leave** für das Schlichten. Der Schnitt der Durchgänge erfolgt in Stufen, wobei jede Stufe um eine Schnitttiefe innerhalb der darüberliegenden bleibt, vom Außenradius des Rohteils abwärts, und Luftschnitte werden ausgelassen. Dafür sind das Rohteil der Aufspannung und ein Kugelfräser mit Zentrumschnitt erforderlich. Führen Sie dann das Schlichten mit einem zweiten Rotary Guided ohne Schnitttiefe aus. Siehe [Schnitttiefe bei Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Eine Endschleife oder eine andere Führung, die entlang der Achse umkehrt, zwei Führungen, die sich an einer Station widersprechen, ein flaches Werkzeug sowie ein angegebener Voreilwinkel oder ein seitliches Schwenken werden abgelehnt, und die Meldung nennt sie beim Namen. Die Einstellungen und die vollständige Liste stehen in der [Referenz zu Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Nicht implementiert

- Das Wickeln einer 2D-Zeichnung (Gravurtext oder ein Muster) um einen Zylinder. Engrave und Trace führen Schnitte in flachen Ebenen aus; kein Arbeitsgang wickelt eine Zeichnung auf einen Rundtisch ab.
- Zeitreziproker Vorschub für beliebige Rundtisch-Konfigurationen. Die kontinuierlichen Modi für Tormach und Haas decken einen A-Rundtisch um X ab.
- Eine Einstellung für eine axiale Grenze von Rotary Parallel. Allein das Rohteil bestimmt, welche Stirnfläche stehen bleibt.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
