+++
title = "2D-Fräsen: Arbeitsgänge"
description = "Ein Abschnitt je Art für 2D-Fräsen und Bohrungen: wofür sie dient, ihre wichtigsten Einstellungen und Standardwerte, was sie auswählt und welche Ablehnungen Ihnen am wahrscheinlichsten begegnen."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Seite ist die Referenz für die Arten in den Gruppen **Milling 2D** und **Drilling** des Menübands [Arbeitsgänge](@/guide/operations/_index.md) (für Probe siehe [Antasten](@/guide/operations/operations-probing.md)). Zu den Registerkarten selbst und dazu, was ein Klick auswählt, siehe jene Seite; was eine Ablehnung allgemein bedeutet, steht unter [Eine Ablehnung lesen](@/guide/reference/refusals.md).

Längen sind in mm angegeben (Zoll in einem Zoll-Dokument), Vorschübe in mm/min (in/min). Die folgenden Standardwerte sind die, mit denen ein neu erstellter Arbeitsgang beginnt: Vorschub 1200, Vorschub beim Eintauchen 300, Gleichlauffräsen eingeschaltet, Sicherheitshöhe 25 über der Oberseite des Rohteils, Oberkante an der Oberseite des Modells, Unterkante an der Unterseite des Modells, Schnitttiefe 5, seitliche Zustellung 3 und, wo eine Art eine hat, eine Rückzugsebene 10 über der Oberseite des Rohteils. Ein Arbeitsgang, dessen Art geändert wurde, behält die Zahlen, die er bereits hatte. Pocket, 2D Adaptive und 2D Offset legen ihre Helix zum Eintauchen auf 0.4 x den Werkzeugradius aus, wenn sie mit einem Werkzeug erstellt werden.

Jede Art prüft ihr Werkzeug. Face, Contour, Pocket, Adaptive, Offset, Slot, Trochoidal slot, Circular und Bore schneiden mit einem flachen Schaftfräser oder Torusfräser; ein Slot mit einem **Floor radius** (eine Nut mit rundem Boden) schneidet mit einem Kugelfräser; Trace und Engrave akzeptieren jeden Fräser oder ein Kegelwerkzeug; V-Carve akzeptiert nur einen Fasenfräser (V-bit); Slot Undercut akzeptiert nur einen T-Nutenfräser, Scheibenfedernutfräser, Schwalbenschwanzfräser oder Lollipop-Fräser. Ein falsches Werkzeug wird abgelehnt, und die Meldung nennt es beim Namen ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), und bei einem Dokument ohne geeignetes Werkzeug werden Sie aufgefordert, eines zur Werkzeugbibliothek hinzuzufügen.

Verwenden Sie Ctrl+click, um eine Feature-Auswahl aus mehreren Kanten aufzubauen. CamCraft akzeptiert die erste Kante, auch wenn diese Kante allein keinen Bereich definieren kann; **Generate** prüft die fertige Auswahl. Eine scharfgeschaltete Zeile Boundary akzeptiert Flächen und Kanten unabhängig vom Auswahlmodus der Symbolleiste. Ihre offene Begrenzung kann getrennte Ketten enthalten, zwischen denen der Bereich erhalten bleibt. Sich kreuzende, berührende oder mehrdeutige Ketten werden abgelehnt; Contour fährt weiterhin an einer einzigen offenen Begrenzungskette entlang. Include- und Exclude-Begrenzungen müssen geschlossen bleiben. Eine Include- oder Exclude-Begrenzung kann auch eine geschlossene Kette oder ein ganzer Layer einer platzierten DXF-Skizze sein. Eine offene Kette wird dort abgelehnt, und die Meldung nennt sie beim Namen ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Eine Begrenzung schränkt die Werkzeugbahn ein, oder sie wird abgelehnt. Bei einem Räum-Arbeitsgang wie 2D Pocket gilt: Ein Include, das vollständig innerhalb des bereits bearbeiteten Bereichs liegt, "adds no area, so it limits nothing" (fügt keine Fläche hinzu und begrenzt daher nichts) und wird beim Generieren abgelehnt, wobei die Meldung es beim Namen nennt: Um den Schnitt innerhalb dieser Schleife zu halten, legen Sie sie stattdessen als **Boundary** fest. Eine Begrenzung, die entlang der Werkzeugachse des Arbeitsgangs genau von der Kante her gesehen wird, umschließt dort keine Fläche und wird abgelehnt, wenn Sie sie festlegen. Eine Werkzeugbahn, die vor dieser Regel gespeichert wurde, zeigt einmal **Stale** an und wird erneut generiert.

Unter **Geometry > Boundary > Tool** verschiebt **Inside boundary offset** die ausgewählte Kanten- oder Flächenschleife vor der Werkzeugeingrenzung: Ein positiver Wert vergrößert den Bereich nach außen, ein negativer Wert verkleinert ihn. **Outside boundary offset** verschiebt nur die rohteilseitige Grenze einer offenen Begrenzung; die ausgewählte Kante bleibt an ihrem Platz. Beispielsweise zieht Outside boundary offset -2 mm die Leerschnitt-Durchgänge 2 mm nach innen, ohne die bauteilseitige Kante zu verschieben. Ein geschlossener Bereich hat keine Außenseite, daher hat diese Einstellung dort keine Wirkung. Sich kreuzende oder mehrdeutige Begrenzungen werden weiterhin abgelehnt; korrigieren Sie die Auswahl, statt einen Versatz hinzuzufügen.

Blau zeigt den Verfahrweg des Arbeitsgangs; gestricheltes Orange zeigt Anfahrt und Rückzug; Grau zeigt das Werkstück. Diese Schemazeichnungen sind keine erzeugten NC-Werkzeugbahnen und haben keinen Maßstab.

<a id="dxf-profiles"></a>

## DXF-Profile

Ein DXF-Profil gehört zum Rohteil einer Aufspannung; es ist kein Volumenkörpermodell. Siehe [DXF-Profil platzieren](@/guide/set-up/setups.md#place-a-dxf-profile). Ein 2D-Arbeitsgang kann das Profil als Quelle angeben. **2D-Kontur, 2D-Fase, Trace, Gravieren, Nut, Trochoidale Nut, 2D-Tasche, 2D Adaptive und 2D-Versatz erzeugen aus ausgewählten Ketten oder Layern.** Andere 2D-Arten, darunter Planfräsen, lehnen unter Nennung des Namens ab und hinterlassen keine Werkzeugbahn. 2D-Kontur, 2D-Fase, Trace und Gravieren erzeugen auch aus einem ganzen Profil. Die Fase erfordert geschlossene gezeichnete Ketten: Eine offene Zeichnung ergibt keine Materialseite. Um eine offene Kante des Bauteils anzufasen, wählen Sie stattdessen diese Kante am Modell aus; eine offene Modellkante erhält ihre Seite von der Wand darunter. Kontur, Trace und Gravieren unterstützen auch offene Ketten mit eigenen Einschränkungen. Ein ganzes Profil wird als Quelle für 2D-Tasche, Adaptive und Versatz abgelehnt. Wählen Sie stattdessen die gewünschten geschlossenen Ketten oder einen Layer aus. Nut und Trochoidale Nut erfordern eine ausgewählte Nutkontur oder Mittellinie, nicht das ganze Profil. Ein Arbeitsgang bearbeitet eine Kette: Legen Sie für jede Nut eines Layers einen eigenen Arbeitsgang an. Eine Mittellinie kann gerade oder gekrümmt sein (Linien und tangentiale Bögen, siehe Nut unten). Eine geschlossene Kette wird immer als Nutkontur gelesen, nie als Mittellinie. Draht-Kontur, außerhalb der Gruppe Fräsen, unterstützt eine ausgewählte geschlossene Kette, vorbehaltlich ihrer Draht- und Rohteilprüfungen. Ein Profil hat keine Modelloberseite oder -unterseite: Verwenden Sie Rohteil- oder feste Höhenbezüge. Angestellte 3+2-Arbeitsgänge auf Profilen werden abgelehnt.

Bei [2D-Fase](#2d-chamfer) erlaubt es eine gezeichnete Kette nicht, ein verbleibendes Bauteil anzufasen. Die Überlappungsprüfung über die gesamte Auswahl verwendet die abgetasteten Bereiche mit dem unten beschriebenen Zuschlag für Kurven und Raster. Sie ist kein exakter Schnittpunkttest für die ursprünglichen Kurven. Identische Ketten und verschachtelte Ketten mit gemeinsamer Begrenzung werden ebenfalls abgelehnt. Diese Prüfungen gelten vor der Erzeugung bei jedem Spitzenversatz und jeder Materialseite, einschließlich Auto. Getrennte, strikt verschachtelte, sich an Kanten berührende und sich in Punkten berührende abgetastete Bereiche bleiben zulässig, vorbehaltlich der unten beschriebenen Prüfungen von Seite, Werkzeug und Versatzfreiraum. Analytisch verschachtelte Kurven, die näher beieinander liegen als ihr Abtastfehler, können sich kreuzende abgetastete Begrenzungen haben und abgelehnt werden. Auch winzige Aliasing-Effekte des Rasters können aus einer echten Berührung eine Ablehnung wegen zusammenfallender Begrenzungen machen; dies ist keine Garantie, dass jede echte Berührung oder verschachtelte Kurve erzeugt wird.

## Aufmaß an der Bodenfläche

Stellen Sie unter **Heights** in **Face**, **2D-Kontur** oder **2D-Tasche** die Einstellung **Aufmaß an der Bodenfläche** ein, um die letzte Schnittebene anzupassen. Ein positiver Wert lässt Material über **Bottom Z** oder **Cut Z** stehen. Ein negativer Wert schneidet unter diese Höhe, wo die Prüfungen von Bauteil, Rohteil und Spannvorrichtung es zulassen. Null behält die üblichen Schnittebenen bei. **Stock to leave** legt weiterhin das radiale Wandaufmaß fest. CamCraft lehnt eine letzte Ebene ab, die auf oder über **Top Z** des Arbeitsgangs liegt. Für ein Aufmaß ungleich null bei **Face** aktivieren Sie **Stage down to Cut Z** und stellen **Top Z** und **Stepdown** ein. **Top Z** gibt CamCraft eine ausdrückliche Grenze für den letzten Schnitt vor. Lassen Sie bei **Face** in einer einzigen Ebene ohne **Top Z** den Wert **Aufmaß an der Bodenfläche** auf null.

Ältere Projekte und Schnittrezepte ohne gespeicherten Wert für **Aufmaß an der Bodenfläche** werden mit null geladen. Eine Bibliothek mit irgendeinem Aufmaß ungleich null verwendet die Schnittrezept-Version 2. Ein älteres CamCraft lehnt die gesamte Bibliothek ab, solange irgendein Rezept darin ein Aufmaß ungleich null hat. Eine Bibliothek, deren Aufmaße alle null sind, verwendet Version 1.

## Planfräsen

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Ansicht von oben auf parallele Durchgänge beim Planfräsen über die Rohteiloberseite.](../../../operation-paths.svg#Face)

**Zweck:** das Rohteil über dem Bauteil abtragen, meist als erster Arbeitsgang. Ein neues Planfräsen führt seine Schnitte stufenweise von der Rohteiloberseite bis zur Oberseite des Bauteils aus. Startpunkt und Austritt sind **Automatic**. In der geöffneten Gruppe **Geometry** tragen **Pick start** oder **Pick exit** und ein Klick auf das Bauteil oder das Rohteil den Punkt ein; der Generator fängt ihn auf eine Ecke der Fläche. **Type X Y** geht von der automatischen Ecke aus. Wählen Sie diesen Arbeitsgang statt einer Tasche, wenn die zu räumende Fläche die gesamte Rohteiloberseite ist und nicht ein Bereich innerhalb des Bauteils.

**Auswahl:** keine erforderlich. Standardmäßig wird der gesamte Rohteilumriss plangefräst (Planfräsen); eine Auswahl begrenzt die Bearbeitung auf einen kleineren Bereich.

Wenn Sie eine Fläche auswählen, zeigt die Höhenlegende im Ansichtsfenster unter **Cut** eine Zeile **Picked face**: die Höhe der Fläche und das Rohteil darüber. Die Zeile ändert keine Höhe. Ergibt die Auswahl keine Ebene, gibt die Zeile an, warum und was stattdessen auszuwählen ist. Zum Beispiel hat ein "open body" (offener Körper) ein Loch in seinem Netz: Reparieren Sie das Netz oder wählen Sie eine Fläche eines geschlossenen Körpers aus. In einer schmalen Ansicht belegt die Zeile zwei Zeilen oder zeigt nur die Höhe oder die Ursache.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Cut Z | Modelloberseite + 0 (Rohteiloberseite + 0, wenn kein Bauteil geladen ist) |
| Höhen | Stage down to Cut Z (Top Z, Stepdown) (stufenweise bis Cut Z; Schnitttiefe) | ein: Top Z leer (ab Rohteiloberseite), Stepdown (Schnitttiefe) 0.5 mm |
| Höhen | Aufmaß an der Bodenfläche | 0 |
| Durchgänge | Stepover (Y spacing) (Arbeitseingriff, Y-Abstand) | 3 |
| Durchgänge | Holes (Löcher) | Lift over (or Cut across air, lift over islands; Cut straight through) (darüber heben; im Leerschnitt queren, über Inseln heben; gerade durchschneiden) |
| Durchgänge | Pass starts at (Durchgang beginnt bei) | Auto, nicht verwendet: Die Zeilen verlaufen von Kante zu Kante, daher gibt es keine Reihenfolge von innen oder von außen |

Aktivieren Sie unter **Passes** die Option **Arc turns at row ends**, um die Wenden zwischen den Planfräszeilen abzurunden. Mit **Arc radius = half the row spacing** ist die Wende ein Halbkreis, wo dieser Platz hat. Um einen kleineren Wert für **Arc radius** einzustellen, deaktivieren Sie dieses Kontrollkästchen. Wo Platz ist, verbindet CamCraft zwei Viertelbögen mit einer geraden Bewegung außerhalb des Planfräsbereichs.

**Do not touch** befindet sich unter **Geometry > Boundary > Boundaries**. Wählen Sie **Pick protected**, wählen Sie Modellflächen oder Kantenketten aus, dann **Done** und **Apply**. **Clearance** fügt Freiraum um die gesamte Werkzeugbaugruppe (Schneiden, Schaft und Werkzeugaufnahme) hinzu. Die Planfräszeilen enden vor geschützten Elementen, wenn auf jeder Ebene ausreichend sicherer Platz bleibt; das Material dort bleibt unbearbeitet. Wenn ein geschütztes Element eine oder mehrere tiefere Planfräsebenen blockiert, sodass das Planfräsen oberhalb von **Cut Z** enden würde, lehnt CamCraft den Arbeitsgang unter Nennung des Namens ab (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`), statt nur mit einem Hinweis vorzeitig anzuhalten. Wenn keine Ebene sicheren Platz zum Planfräsen bietet, lehnt CamCraft mit `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains` ab. Geschützte Elemente bleiben hervorgehoben, solange der Arbeitsgang ausgewählt ist.

**Der größte Arbeitseingriff.** Ein Planfräsen lehnt einen Arbeitseingriff ab, der breiter ist als das, was sein Werkzeug in einer Zeile räumt: Zwischen zwei Zeilen bliebe eine Rippe stehen. Ein Schaftfräser räumt seinen Durchmesser. Ein Torusfräser räumt seine ebene Stirnfläche, also den Durchmesser abzüglich zweier Eckenradien: Ein Torusfräser mit 10 mm und 1 mm Eckenradius erlaubt höchstens 8 mm. Ein Planfräser mit Wendeschneidplatten räumt seinen Schnittdurchmesser an der Spitze (DC) abzüglich zweier Schneideneckenradien, nicht den größeren Durchmesser am oberen Ende seiner Schneide: Ein 45-Grad-Fräser mit DC 50 und einer Schneidenecke von 0.8 mm erlaubt höchstens 48.4 mm. Ein neues Planfräsen beginnt bei jedem Werkzeug mit 3 mm, stellen Sie daher für einen 2-mm-Schaftfräser einen kleineren Arbeitseingriff ein. Ein Planfräsen, das nur eine Zeile benötigt, liest keinen Arbeitseingriff.

**Was die ebene Stirnfläche nicht erreicht.** Ein Torusfräser oder ein Fräser mit einem Einstellwinkel lässt Material über Cut Z stehen, wo seine ebene Stirnfläche nicht hinreicht: entlang einer Wand, entlang der Kanten einer Fläche, die breiter als die Stirnfläche ist und nur eine Zeile benötigt, und neben einer überbrückten Bohrung. Der Arbeitsgang wird dann als unvollständig angezeigt, und sein Hinweis gibt die Größe an: die Breite eines Streifens, die Höhe und Breite eines Eckgrats oder die Fläche neben den Bohrungen. Ein flacher Schaftfräser lässt keinen solchen Grat stehen.

**Häufige Ablehnungen:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (Arbeitseingriff lässt Streifen, die das Werkzeug nicht erreicht); "staged facing needs a positive stepdown" (stufenweises Planfräsen braucht eine positive Schnitttiefe); "Top Z (first cut level) is below Cut Z" (erste Schnittebene liegt unter Cut Z); "clearance plane not above the first cut level" (Sicherheitsebene nicht über der ersten Schnittebene); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (Planfräsen bis Cut Z mit Abstand zu geschützten Elementen nicht möglich).

<a id="2d-contour"></a>

## 2D-Kontur

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Ansicht von oben auf ein versetztes Profil (Versatz), das um eine Wand herum abgefahren wird.](../../../operation-paths.svg#Contour)

**Zweck:** eine Wand, innen oder außen, die auf mehreren Ebenen abgefahren wird: Konturen, Zapfen und Bohrungen. Wählen Sie diesen Arbeitsgang statt einer Tasche, wenn nur die Wand bearbeitet werden muss.

**Auswahl:** Flächen oder geschlossene Kantenketten für die Wand; eine offene Kette kann als offene Begrenzung hinzugefügt werden.

**Die Kontur-Seite.** 2D-Kontur hat eine einspaltige Seite, keine Registerkarten. Ein Statusband oben zeigt ein Zustandswort an: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** oder **Blocked**. Darunter enthalten sechs aufklappbare Gruppen die Einstellungen: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** und **Accuracy and output**. Eine zugeklappte Gruppe zeigt eine einzeilige Zusammenfassung ihrer Werte, und eine Gruppe mit einem Problem zeigt ein Warnzeichen. Jede Höhenzeile (**Clearance**, **Retract**, **Top**, **Bottom**) zeigt darunter ihr Ergebnis als Z bezogen auf den Werkstücknullpunkt der Aufspannung; wo kein Z bezogen auf den Werkstücknullpunkt angegeben werden kann (bei einem gedrehten oder gewendeten Werkstückkoordinatensystem oder bei einem mit Bauteil in der Spindel), zeigt sie das Welt-Z und gibt den Grund an. **Generate**, **Apply** und **Close** befinden sich am Fuß der Seite; **Rename**, **Clear toolpath**, **Discard edits** und **Delete operation** befinden sich in ihrem Menü für weitere Befehle.

**Finish in this operation** (Gruppe Passes) führt nach dem Durchgang zum Schruppen eine Folge zum Schlichten aus. Ist die Option aus, hat der Arbeitsgang keinen Datensatz zum Schlichten. Ist sie ein, beginnt er mit **Finish allowance** (`A`) von 0.25 mm (das radiale Material über **Stock to leave** `S` hinaus, das die Durchgänge zum Schlichten abtragen), **Finishing passes** (`N`) 1 (1 bis 64) und **Spring passes** 0 (0 bis 4).

- **Radiale Bänder:** Das Band zum Schruppen schneidet bei `S + A`, jeder Durchgang `i` (`1..=N`) zum Schlichten schneidet bei `S + A * ((N - i) / N)`, sodass der letzte Schlichtdurchgang bei `S` liegt, und jeder Leerschnitt wiederholt diese letzte Werkzeugbahn an der Wand bei `S`. Das endgültige **Stock to leave** (`S`) bleibt an Wand und Bodenfläche stehen. Zum Beispiel ergeben `S = 0` mm, `A = 0.30` mm, `N = 2` und `1` Leerschnitt die Aufmaße der Bänder von `0.30, 0.15, 0, 0` mm: Das Band zum Schruppen lässt `0.30` mm stehen, Schlichtdurchgang 1 lässt `0.15` mm stehen, Schlichtdurchgang 2 schneidet auf `0` mm (`S`), und der Leerschnitt wiederholt diese Werkzeugbahn an der Wand bei `0` mm. Mit `S = 0.10` mm und denselben Werten für `A`, `N` und Leerschnitt ist jedes Band um `0.10` mm größer (`0.40, 0.25, 0.10, 0.10`), und es bleiben `0.10` mm Aufmaß stehen; das Aufmaß zum Schlichten `A` ist das Material zwischen dem Band zum Schruppen und `S`, nicht das endgültige Restmaterial.
- **Schlichtvorschub:** **Override finish feed** (Gruppe Tool) kopiert beim Aktivieren den aktuellen Wert von **Feed** in **Finish feed** und hält ihn dann unabhängig von späteren Änderungen an **Feed**; wird die Option deaktiviert, übernehmen die Durchgänge zum Schlichten und die Leerschnitte wieder **Feed**. Die Überschreibung bleibt im Arbeitsgang gespeichert, während die Sequenz ausgeschaltet ist.
- **An- und Abfahrwege, Rückzüge und Ablehnungen:** Jedes Band verwendet die Einstellungen für die An- und Abfahrwege des Arbeitsgangs erneut und fährt zwischen radialen Bändern auf die Sicherheitsebene zurück (Rückzug). Die bestehenden Einschränkungen der Fräserradiuskorrektur (G41/G42) gelten, und wenn ein späteres Band nicht sauber geschnitten werden kann (kein sauberer Schnitt), wird der Arbeitsgang abgelehnt, und die Meldung nennt ihn beim Namen.
- **Wann ein separater Arbeitsgang sinnvoll ist:** Verwenden Sie getrennte Arbeitsgänge zum Schruppen und Schlichten, wenn das Schlichten ein anderes Werkzeug oder eine andere Strategie zum Eintauchen erfordert, und verwenden Sie zum Ausräumen einer Taschenfläche einen separaten Durchgang zum Schlichten mit **2D-Tasche**, anstatt eine flächenräumende Werkzeugbahn zu wiederholen. Apply sendet die Werte über dieselbe rückgängig machbare Bearbeitung wie MCP, und ein ungültiger Wert wird abgelehnt, wobei die Meldung ihn benennt.

Bei einem platzierten DXF-Profil hat jede offene Kette einer Skizze unter **Per-chain overrides** die Auswahl **Centerline**, **Left** oder **Right**. Left und Right setzen die Werkzeugmitte um einen Fräserradius plus **Stock to leave** von der Kette ab. Das in der Importreihenfolge erste Grundelement, das zur Kette gehört, legt deren Richtung fest. Direkte Elemente kommen vor aufgelösten INSERTs; die eigenen Elemente eines Blocks kommen vor verschachtelten INSERTs. Die Spiegelung wird vor dieser Auswahl angewendet. Grundelemente mit gemischten Richtungen haben keine einheitliche Zeichenrichtung, prüfen Sie daher die gemeldeten Endpunkte und die Vorschau. Left und Right verwenden diese Richtung nach **Reverse**; eine Änderung der Einstellung für Gleichlauffräsen im Arbeitsgang ändert die Schnittrichtung, nicht die gewählte physische Seite. Centerline behält die bestehende Fahrt auf der Kette (Mittellinie) bei. Eine ausdrückliche Wahl von Left/Right hat für diese Kette Vorrang vor der Einstellung Side des Arbeitsgangs. Geschlossene Ketten einer Skizze behalten ihre Auswahl Auto, Inside und Outside.

Wird die Geometrie neu gewählt oder die Quelle geändert, werden übernommene Left/Right-Einstellungen für nicht mehr gewählte Ketten entfernt; Undo stellt die Quelle und ihre Einstellungen gemeinsam wieder her. Alte, inaktive Zeilen mit Inside/Outside oder Reverse haben keine Wirkung. Eine ausdrücklich angegebene Left/Right-Zeile muss eine gewählte offene Kette benennen; andernfalls wird sie abgelehnt, wobei die Meldung sie benennt, auch nach dem Öffnen eines Projekts. Wenn das gewählte Profil nicht gelesen werden kann, behält CamCraft dessen Einstellungen bei und meldet den Lesefehler, anstatt sie stillschweigend zu löschen.

MCP verwendet dieselbe Einstellung in `set_operation_geometry`: Eine Auswahl vom Typ `sketch_chain` kann `"side":"left"` oder `"side":"right"` enthalten, optional mit `"reverse":true`. Lassen Sie `side` weg oder geben Sie `null` an, um eine offene Mittellinie zu erhalten. Für eine offene Kette einer Skizze liefert `list_features` die Werte `drawn_start` und `drawn_end` in Weltkoordinaten. Wählen Sie Left/Right mit Blick von `drawn_start` in Richtung `drawn_end` und wenden Sie dann Reverse an. Bei einer geschlossenen Kette sind beide Felder null. Die älteren Felder `start` und `end` behalten ihre kanonische Reihenfolge für bestehende Clients und den unveränderten Verfahrweg auf einer Mittellinie ohne Seitenwahl; sie geben nicht die Zeichnungsrichtung an. Inside/Outside bei einer offenen Kette und Left/Right bei einer geschlossenen Kette werden abgelehnt, wobei die Meldung die Kette benennt. Diese Einstellungen je Kette ändern nicht die Bedienelemente unter **Boundaries** für die Materialseite und gelten nicht für 2D Chamfer.

Eine Kette einer Skizze mit Seitenwahl, die sich selbst berührt, sich selbst erneut nachfährt oder einen gefalteten Versatz hat, wird abgelehnt, wobei die Meldung die Kette benennt. Ihre Hauptfahrt, ihr Eintauchen, ihre An- und Abfahrwege und die Verlängerungen der An- und Abfahrwege müssen in Schnitttiefe von den gewählten geschlossenen Wänden und den offenen Wänden mit Seitenwahl mindestens den Fräserradius plus **Stock to leave** Abstand halten. Die zulässige Streiftoleranz ist der kleinere Wert von 0.01 mm und der Hälfte dieses Versatzes; eine tatsächliche Berührung wird weiterhin abgelehnt. Ein An- oder Abfahrweg, der einen anderen Schenkel dieser Wand kreuzt, wird auch bei Aufträgen nur mit Rohteil abgelehnt. Werkzeugbahnen geschlossener Ketten werden ebenfalls gegen die offenen Wände mit Seitenwahl geprüft, einschließlich der Höhe ihrer Oberkante an der Quelle, wenn diese in den Schnitt übernommen wird. Eine Ablehnung nennt die Wand und die gerade geschnittene Kette oder gibt an, dass es sich um eine Gruppe handelt, wenn mehrere geschlossene Konturzüge in einem Durchgang geschnitten werden. Offene Mittellinien ohne Seitenwahl sind keine Wände und behalten ihre angeforderte Bewegung, aber ihre endgültigen Schnitte müssen ebenfalls von einer Wand mit Seitenwahl im selben Arbeitsgang frei bleiben. Verwenden Sie für eine beabsichtigte Kreuzung einen separaten Arbeitsgang für die Mittellinie. Ohne offene Kette mit Seitenwahl bleibt das bisherige Verhalten unverändert. Mittellinien ohne Seitenwahl behalten auch ihre bisherigen Ablehnungsmeldungen. Stege und an der Quelle gewählte Startpunkte bzw. Punkte für den Werkzeugaustritt werden für diese Fahrt ebenfalls abgelehnt. Die bestehenden Prüfungen der Korrektur in der CNC-Steuerung bzw. der Verschleiß-Korrektur bei offenen Ketten gelten weiterhin; An- und Abfahrwege, Tiefenebenen, Eintauchbewegungen und Verbindungsbewegungen verhalten sich wie bisher. Prüfen Sie vor dem Postprozessorlauf die Vorschau und die erzeugte Werkzeugbahn.

Diese zusätzlichen Prüfungen der Wände verwenden Näherungen durch Sehnen, nicht den exakten Abstand zur Kurve. CL-Bögen fordern eine Sehnenpfeilhöhe von 0.001 mm an; die Abtastpunkte von DXF-Ketten fordern je nach Toleranz des Arbeitsgangs 0.0001-0.0005 mm an. Jeder Abtaster begrenzt einen Bogen auf 1024 Segmente. Werden diese angeforderten Fehler erreicht, kann der tatsächliche Sicherheitsabstand über die Streiftoleranz hinaus etwa 0.0015 mm kleiner sein als das abgetastete Ergebnis. Bei einem sehr großen Bogen können die Grenzen des Abtasters dessen Sehnen ungenauer machen. Die Prüfung verlangt dann einen größeren Sicherheitsabstand, sodass diese Grenze weiterhin gilt. Ein vertikaler Bogen (XZ oder YZ) zum Eintauchen kann knapp über dem Material abgelehnt werden, innerhalb des Zweifachen seines eigenen Sehnenfehlers. Wenn die Sehnen einer offenen Kette mit Seitenwahl zu ungenau sind, um ihre eigene Fahrt zu prüfen, wird die Kette abgelehnt, wobei die Meldung sie benennt. Teilen Sie diese Kurve in kürzere Bögen. Eine geschlossene Kette wird nicht allein deshalb abgelehnt, sondern nur, wenn ein Schnitt mit Seitenwahl in ihre Nähe kommt.

Eine Änderung der importierten Geometrie, der Layer oder der Zeichenreihenfolge in einer Quellzeichnung macht einen Arbeitsgang mit einer Left/Right-Kette veraltet. Dies gilt auch für Ketten, die Sie nicht gewählt haben, und für Änderungen, bei denen jede Ketten-ID erhalten bleibt. Erzeugen Sie ihn erneut.

Mit **Do not touch** zeigt die Vorschau weiterhin die nominelle Fahrt. Sie liest die geschützten Elemente, um mit der Entscheidung beim Erzeugen übereinzustimmen; Generate prüft die Werkzeugbahn, die nach dem Beschneiden durch geschützte Bereiche übrig bleibt. In einer Aufspannung mit geschwenktem Werkstücknullpunkt kann die Vorschau eine Fahrt zeigen, die Generate ablehnt.

| Gruppe | Einstellung | Standard |
|---|---|---|
| Geometrie | Side (Seite) | Auto (Inside, Outside); Auto kann sich aufgrund der gewählten Ringe zu Inside auflösen und meldet dies |
| Höhen | Retract (Rückzug zwischen Durchgängen) | Rohteiloberkante + 10 |
| Höhen | Stepdown (Schnitttiefe) | 5 |
| Höhen | Aufmaß an der Bodenfläche | 0 |
| Durchgänge | Stock to leave (Aufmaß) | 0 |
| Durchgänge | Tab count / width / height (Steg: Anzahl / Breite / Höhe) | 0 / 5 / 1 |
| Anfahrweg / Abfahrweg | Lead in/out (Anfahrweg/Abfahrweg) | Linear, Länge 8 (None, Arc, Tangential, Perpendicular) |
| Anfahrweg / Abfahrweg | Entry (Eintauchen) | Plunge (Eintauchen), Helixradius 1 |
| Genauigkeit und Ausgabe | Tolerance (Toleranz) | 0.01 |

Ein Steg darf nicht höher als der Schnitt sein. Bei eingeschalteten Stegen wird eine Steghöhe über der Schnitttiefe (Top Z minus Bottom Z) abgelehnt, wobei die Meldung sie benennt, zum Beispiel "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)" (Steghöhe größer als die Schnitttiefe), sodass ein Sprung über einen Steg nie über die Sicherheitsebene hinaus ansteigen kann.

**Stegpositionen.** Standardmäßig werden die Stege gleichmäßig um jeden geschlossenen Ring verteilt. Um jeden Steg dort zu platzieren, wo der Auftrag ihn braucht, geben Sie seine Position als X/Y-Punkt im Modell an: über MCP mit `edit_operation` und `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (die Anzahl muss der Zahl der Positionen entsprechen); die Projektdatei speichert sie unter `picks.tabs`, und eine solche Datei wird als Version 104 gespeichert, sodass ein älteres CamCraft sie ablehnt, anstatt die Stege gleichmäßig zu verteilen. Die Seite Contour zeigt vorerst nur die Steganzahl. Jede Position gehört zu dem geschlossenen Ring, der ihr am nächsten liegt – wählen Sie auf der Wand oder daneben, innerhalb von anderthalb Werkzeugdurchmessern plus dem Aufmaß von der Werkzeugbahn des Fräsers – und dort wird ein Steg zentriert. Jeder Ring, den die Steganzahl mit Stegen versehen würde – jeder unterhalb der Stegoberkante geschnittene Ring, bei einer Kontur über das ganze Modell die Ringe jedes Tiefenbands –, braucht mindestens eine Position: Ein Ring ohne Position könnte sein Teil freischneiden, daher wird die Kontur abgelehnt, und der in der Ablehnung angegebene Ort markiert diesen Ring. Nur ein Ring, auf den kein Steg passt, bleibt unterhalb der Stegoberkante ganz stehen, so wie bei der Steganzahl. Eine Ablehnung benennt einen Steg mit seiner Nummer in der Liste. Für den Steg gilt dieselbe Regel wie für einen gezählten Steg: Unterhalb der Stegoberkante bleiben seine Breite plus der Werkzeugdurchmesser ungeschnitten, breiter, wo eine Ecke oder ein An- oder Abfahrweg dies erfordert, um die Breite zu halten; verschoben wird er nie. Eine Position, an der die Regel nicht eingehalten werden kann, wird abgelehnt, wobei die Meldung sie benennt, und nichts wird geschnitten: außerhalb aller Ringe, zwei Stege, die sich überschneiden oder zu einem zusammenwachsen, ein Steg, der länger als sein Ring ist, ein Ring, der nicht unterhalb der Stegoberkante geschnitten wird, ein Steg, in den ein anderer Schnitt hineinschneidet. Ein Startpunkt neben angegebenen Positionen, eine geschwenkte Kontur (3+2), eine DXF-Skizze als Quelle, offene Züge und Elemente unter **Do not touch** führen vorerst dazu, dass angegebene Positionen abgelehnt werden; die Auswahl im Ansichtsfenster und eine Liste auf der Seite Contour folgen im nächsten Ausbauschritt.

**Side Auto bei einem gewählten Ring** liest das Bauteil auf der eigenen Höhe des Rings. Die Funktion schaut knapp unter die Oberkante und knapp über die Unterkante der Höhenspanne der Auswahl und fragt, auf welcher Seite Material liegt. Der Rand einer Sacklochbohrung wird daher von innen geschnitten, obwohl die Bodenfläche der Bohrung von oben gesehen den Umriss des Bauteils ausfüllt. Wenn die beiden Höhen nicht übereinstimmen oder auf beiden Seiten Material liegt, lehnt Auto ab und benennt das Problem in der Meldung: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Stellen Sie Side dann selbst ein. Wenn auf keiner Höhe auf einer der Seiten Material zu sehen ist (ein Blechteil), entscheidet der Umriss des Bauteils.

Ein gewählter Ring, dessen gewählte Seite auf jeder Höhe im Bauteil steht, wird ebenfalls abgelehnt, statt nur die oberste Ebene im Luftschnitt zu schneiden. Beispiel: Outside an einer Bohrungswand: Die Meldung nennt den Ring, die Oberkante des Bauteils und die Abhilfe: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Eine Kontur über das gesamte Modell bleibt unverändert. Wo eine Kontur über das gesamte Modell zwischen den Bereichen, die der Fräser an zwei Umrissen überstreicht, Rohteilmaterial stehen lässt, nennt ein Hinweis die Stelle und die Höhe ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Die Werkzeugbahn ist dieselbe; räumen Sie dieses Rohteilmaterial mit einer Tasche aus oder prüfen Sie, ob die Wand stehen bleiben kann.

Ein auf einem Bauteil gewählter offener Kantenzug schneidet auf seiner Luftschnittseite, mit einem Versatz um den Werkzeugradius plus Aufmaß. Bei einem stattdessen auf dem Rohteil gewählten Kantenzug legt **Side** den Versatz fest: Inside geht zum Rohteil hin und Outside vom Rohteil weg. Auto geht vom Bauteil weg; dafür ist ein Bauteil nötig, dessen Seite auf jeder Höhe eindeutig ist. Eine nicht eindeutige Seite wird abgelehnt. Prüfen Sie die erzeugte Werkzeugbahn vor dem Postprozess. CamCraft lehnt einen offenen Kantenzug ab, dessen Luftschnittseite wechselt oder dessen Versatz in das zu behaltende Bauteil schneidet. Ein Kantenzug mit dem Bauteil als Quelle, neben dem kein Bauteilmaterial liegt, fährt weiterhin auf der Mittellinie, und die Hinweise zur Werkzeugbahn sagen das.

Aktivieren Sie auf **Passes** die Option **Arc turns at corners**, um Ecken, die zum Luftschnitt hin abbiegen, mit einer Rundung zu versehen. Ecken, die zum Bauteil hin abbiegen, bleiben scharf, und die Hinweise zur Werkzeugbahn kennzeichnen sie. **Arc radius = tool radius** ist die automatische Einstellung. Deaktivieren Sie sie, um einen **Arc radius** einzugeben.

Ein innenliegendes Eintauchen mit **Ramp** senkt sich entlang des Anfahrwegs und des Rings im Eintauchwinkel ab. Ein nicht gesetzter Eintauchwinkel bedeutet 3 degrees, unabhängig vom Winkel der Leerwege. Wenn für diese Rampe zu wenig Platz ist, meldet die Werkzeugbahn die Ersatzlösung und verwendet den Vorschub zum Eintauchen. Lesen Sie die erzeugten Hinweise zum Eintauchen.

Bei einer Außenkontur senkt sich **Ramp** auch entlang des Anfahrwegs und des Rings auf jede Höhe ab. **Helix** verwendet dieselbe Rampe, keine helixförmige Umlaufbahn; ein Hinweis zur Werkzeugbahn erklärt die Ersetzung einmal. Die Voreinstellung **Plunge** bleibt unverändert. Wo auf der Höhe Stege stehen oder Anfahrweg und Ring für den Rampenwinkel zu kurz sind, verwendet die Werkzeugbahn stattdessen ein streifendes Abtauchen am Anfahrweg und nennt den Grund. Prüfen Sie diese Hinweise und die erzeugte Abwärtsbewegung. Damit wird keine Rampe zwischen jedem Ring auf derselben Tiefe zugesichert.

Ein Eintauchen mit **Arc** an einer Außenkontur fährt neben der Wand hinunter, auf einem Bogen, der in Richtung des ersten Schnitts endet. Der Eilgang endet auf der **Plunge height** über der Oberkante des Rohteils (standardmäßig 2 mm), wie bei den anderen Arten des Eintauchens. Dann fährt das Werkzeug mit dem Vorschub zum Eintauchen zum Anfang des Bogens hinunter. Der ganze Bogen läuft mit dem Schnittvorschub, sein steiler erster Teil eingeschlossen. Um den Bogen langsamer zu machen, stellen Sie **Entry feeds > Ramp / helix / arc feed** ein.

Eine Rampe über einen gekrümmten oder bogenförmigen Anfahrweg bleibt im Luftschnitt des Anfahrwegs, wenn die Absenkung dort Platz hat, und läuft nur dann auf dem Ring, wenn der Anfahrweg leer oder zu kurz ist. Bogenabschnitte der Rampe werden als Helixbögen mit der Toleranz des Arbeitsgangs ausgegeben, nicht als viele kurze gerade Sehnen; der Rampenwinkel wird bei beiden eingehalten. Dies ersetzt die frühere Rampe, die bis an die Wand weiterlief.

Bei Korrektur in der CNC-Steuerung oder Verschleißkorrektur (**In control (G41/G42)** oder **Wear (G41/G42)** unter **Accuracy and output > Cutter compensation > Compensation**) werden Ramp und Helix sowohl beim Eintauchen (**Entry > Type**) als auch bei Höhenübergängen (**Linking > Level to level**) abgelehnt, und die Meldung benennt den Fall (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Da sich die Rampe entlang des Anfahrwegs und des Rings absenkt, bevor G41/G42 wirksam wird, gilt das Register für Fräserradius oder Verschleiß der CNC-Steuerung nicht für diese Abwärtsbewegung, und sie könnte in die fertige Wand schneiden. Verwenden Sie **Plunge** oder **Arc** für Eintauchen und Übergang, oder wechseln Sie zur Korrektur **In computer**; entfernen Sie nicht die Prüfung der Korrektur, um eine Werkzeugbahn zu erhalten.

**Korrektur in der CNC-Steuerung und Verschleißkorrektur bei einer offenen Kontur.** **In control** und **Wear** funktionieren auch bei einer offenen Kontur, deren Materialseite bekannt ist: eine Skizzenkette, die auf Left oder Right gesetzt ist, eine offene Begrenzung mit der Einschlussart Inside oder Outside und ein offener Kantenzug, der auf einem Bauteil mit Material daneben gewählt ist. Eine offene Mittellinie hat keine Wand, gegen die ein Versatz möglich wäre, und wird weiterhin abgelehnt, mit Nennung des Falls: eine nicht gesetzte Skizzenkette, eine offene Begrenzung auf ihrer Mittellinie (Einschlussart On) oder ein Kantenzug ohne Bauteilmaterial daneben. Wählen Sie für diese Fälle **In computer**. G41/G42 wird beim Hineinfahren wirksam und G40 hebt beim Herausfahren auf, daher brauchen die An- und Abfahrwege Platz: ein An- oder Abfahrweg vom Typ Perpendicular oder Linear, der mindestens so lang wie der Werkzeugradius ist, oder, bei einem An- oder Abfahrweg vom Typ Arc oder Tangential, eine Verlängerung **Before lead-in** und **After lead-out** (**Lead in / Lead out > Extensions**) von jeweils mindestens dem Werkzeugradius. Ein An- oder Abfahrweg vom Typ Linear reicht im Luftschnitt über die offenen Enden hinaus, sodass eine schmale offene Nut trotzdem auf parallelen Spuren angefahren und verlassen werden kann. Stege, Eckenverrundungen, **Overlap past the start**, Leerwege ohne Abheben, Eintauchen mit Ramp und Helix und geschwenkte (3+2) Aufspannungen werden bei Korrektur in der CNC-Steuerung oder Verschleißkorrektur weiterhin abgelehnt, ebenso ein Trimmen durch **Do not touch** und eine Innenecke oder ein Bogen, die im Steuerungsmodus zu eng für den Fräser sind.

<div class="guide-pair">

![Werkzeugbahn einer 2D-Kontur ohne Anfahrweg mit direktem Eintauchen auf die Werkstückecke](../../../images/guide/op-2d-lead-before.png) *Vorher: Ein auf None gesetzter Anfahrweg führt zum Eintauchen direkt auf die Kontur.*

![Werkzeugbahn einer 2D-Kontur mit einem bogenförmigen Anfahrweg von sechs Millimetern, der tangential in die Wand einläuft](../../../images/guide/op-2d-lead-after.png) *Nachher: Der bogenförmige Anfahrweg läuft tangential aus dem freien Rohteilbereich ein.*

</div>

**Häufige Ablehnungen:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (die Bohrung ist enger als das Werkzeug); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (der Spalt ist für einen Schnitt zu schmal); "a Contour's open boundary must be an open chain" (die offene Begrenzung einer Kontur muss eine offene Kette sein); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (die Korrektur ist damit nicht möglich).

2D Contour akzeptiert Flächen und Kanten für **Do not touch** (Gruppe Geometry, **Boundaries**). Das ganze Werkzeug bleibt bei Schnitten, An- und Abfahrwegen, Leerwegen und beim Eintauchen von ihnen frei. Ein Schnitt, der nicht frei bleiben kann, wird abgelehnt, und die Meldung nennt ihn beim Namen.

**Schlichtfolge.** Ist **Finish in this operation** aktiviert (Gruppe Passes), schneidet die Kontur eine Schlichtfolge an gewählten geschlossenen Ringen, an gewählten offenen Kantenzügen und bei Quellen vom gesamten Modell und vom Rohteil. Das Band zum Schruppen schneidet mit dem Aufmaß plus **Finish allowance**. Die Durchgänge zum Schlichten stellen dann in gleichen Teilen bis auf das Aufmaß zu, und jeder Leerschnitt schneidet mit dem Aufmaß. Die Bodenfläche bleibt in jedem Band auf dem Aufmaß. Das Band zum Schruppen schneidet mit **Feed**; die Bänder zum Schlichten und für den Leerschnitt schneiden mit **Finish feed** oder, wenn kein eigener Wert gesetzt ist, mit Feed, und die Vorschübe der An- und Abfahrwege folgen dem Vorschub ihres Bandes. Jedes Band wird neu geplant, mit eigenen An- und Abfahrwegen und Tiefenebenen, und das Werkzeug fährt zwischen den Bändern auf die Sicherheitsebene hoch. Ein radiales Band wird vollständig geschnitten, mit jedem Ring, Kantenzug und jeder Tiefenebene darin, bevor das nächste Band beginnt. Kann ein Band nicht geschnitten werden, wird der Arbeitsgang abgelehnt, und die Meldung nennt das Band und seinen Abstand zur Wand, zum Beispiel `rough band 1 of 2 at 6.0000 mm from the wall`.

Eine Auswahlliste kann geschlossene Ringe zusammen mit offenen Kantenzügen enthalten. Jedes radiale Band schneidet dann zuerst seine Ringe und danach seine Kantenzüge, und das Werkzeug fährt zwischen beiden auf die Sicherheitsebene hoch. Stege, Elemente für **Do not touch**, Korrektur in der CNC-Steuerung oder Verschleißkorrektur, ein 3+2-Schwenken und eine DXF-Skizze als Quelle werden zusammen mit der Schlichtfolge abgelehnt, mit Nennung beim Namen, und nicht als einzelner Durchgang geschnitten.

**Startpunkt auf einem offenen Kantenzug.** Ein Startpunkt, den Sie auf einem offenen Kantenzug des Bauteils oder des Rohteils wählen, wird an dem Ende des Kantenzugs übernommen, an dem der Schnitt beginnt. Der Punkt ist ein Punkt des Kantenzugs, nicht der Werkzeugbahn. Eine Auswahl am anderen Ende, entlang des Kantenzugs oder an einem Start, der zu zwei Enden gehören könnte, wird abgelehnt, und die Meldung nennt das Ende, das Sie wählen müssen.

**Nicht lesbare Bauteile werden abgelehnt.** Eine Kontur meldet keinen Schnitt und kein "the part is solid below it" (das Bauteil ist darunter massiv) mehr, wenn ein Tiefenquerschnitt des Bauteils nicht gelesen werden kann. Werkzeugbahnen für das gesamte Modell, für Bauteile, zum Vermeiden und für ausgewählte Elemente lehnen ab und melden ausdrücklich, dass der Querschnitt nicht gelesen werden kann (zum Beispiel bei einer offenen oder nicht-mannigfaltigen Hülle). Ein Außenumriss, der sich beim Normalisieren zu nichts auflöst, wird nicht mehr als frei gelesen. Reparieren Sie das Modell oder importieren Sie es neu und generieren Sie dann erneut.

**Nicht über Mitte schneidende Werkzeuge.** Ein Werkzeug, das nicht über Mitte schneidet, taucht an einem Anfahrweg oder von Ebene zu Ebene nur dort ein, wo seine gesamte Kreisfläche frei vom deklarierten Rohteil der Aufspannung ist. CamCraft weist dies gegen eine konservative Hülle des Rohteils nach, die um den Netzfehler des Rohteils vergrößert ist (bei einem Rundstab ist die echte Rundung zwischen den Sehnen des Netzes eingeschlossen). Ohne deklariertes Rohteil oder wenn es eine Überlappung der Kreisfläche mit der Hülle gibt, wird das Eintauchen mit namentlicher Meldung abgelehnt, ebenso ein Rohteil, dessen Netzgenauigkeit unbekannt ist.

**Höhe für den Vorschubbeginn.** Die Gruppe **Feed start** auf der Registerkarte Lead in / Lead out (Anfahrweg / Abfahrweg), also die Höhe, an der ein Eintauchen vom Eilgang in den Vorschub wechselt, wird nur von den Arbeitsgängen 2D-Kontur und 2D-Tasche gelesen. Jede andere Art von Arbeitsgang lehnt eine angegebene Höhe mit namentlicher Meldung ab (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** wird weiterhin bei jeder Art akzeptiert. Ein Projekt, das ein früheres Release mit einer angegebenen Höhe bei einer anderen Art gespeichert hat, wird mit der als Auto gelesenen Höhe und mit einem Ladehinweis geöffnet, der den Arbeitsgang nennt.

## 2D-Tasche

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Ansicht von oben auf Durchgänge, die das Innere einer Tasche ausräumen.](../../../operation-paths.svg#Pocket)

**Zweck:** das Innere eines geschlossenen Bereichs bis zu einer Bodenfläche ausräumen, wobei Inseln stehen bleiben. **Detect pockets / slots** auf der Seite Model findet Taschen und legt pro Zeile eine an.

**Auswahl:** eine Fläche als Bodenfläche oder eine geschlossene Kantenkette; eine offene Kette wird als einschließende oder ausschließende Begrenzung abgelehnt.

Wählen Sie bei einem DXF-Profil geschlossene Ketten oder einen Layer des Profils aus. Eine Kette innerhalb einer anderen ausgewählten Kette desselben Profils ist eine Insel. Ketten verschiedener Profile bilden niemals Inseln ineinander. Eine ausgewählte Schleife eines Profils, die um eine Insel eines anderen Profils herum liegt, räumt auch diese Insel ab. Offene und sich teilweise überlappende Ketten werden beim Auswählen mit namentlicher Meldung abgelehnt. Eine Tasche auf DXF-Ketten erlaubt kein Schwenken. Entfernen Sie das Schwenken. Legen Sie die Höhen vom Rohteil aus fest, weil ein DXF-Profil keine Modellhöhen hat. 2D Adaptive und 2D-Versatz akzeptieren dieselbe Auswahl.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Durchgänge | Strategy (Strategie) | Auto (Zigzag, Waterline, Versatzringe); Auto verwendet Waterline bei einem runden Umriss, sonst Zigzag |
| Durchgänge | Stepover (Zeilenabstand) | 3 |
| Durchgänge | Stock to leave (Aufmaß) | 0 |
| Durchgänge | Optimale Last (% von D) | etwa 14.6 (von den Versatzringen verwendet) |
| Durchgänge | Pass starts at (Durchgang beginnt bei) | Auto (Inside, Outside); von Waterline und Offset rings (Versatzringen) verwendet |
| Höhen | Stepdown (Schnitttiefe) | 5 |
| Höhen | Aufmaß an der Bodenfläche | 0 |
| Anfahrweg / Abfahrweg | Entry (Eintauchen) | Helix, Radius 1 (Plunge (Eintauchen), Ramp (Rampe), Arc (Bogen)) |

**Ein für den Postprozessor zu kleiner Schritt.** Der Abstand der Durchgänge (die seitliche Zustellung oder der Schritt, den **Optimal load** ergibt) muss mindestens 0.001 mm betragen, das ist der kleinste Schritt, den eine vom Postprozessor ausgegebene Koordinate darstellen kann. Ein kleinerer Schritt würde Bewegungen ausgeben, die auf dasselbe Wort gerundet werden. Deshalb wird er mit namentlicher Meldung abgelehnt, bevor irgendeine Geometrie aufgebaut wird ("stepover ... mm is below the 0.001 mm posting lattice" (seitliche Zustellung liegt unter dem Ausgaberaster) oder "optimal-load step ..." (Schritt aus optimaler Last)).

**Rampe ohne Rampenwinkel.** Ein Eintauchen mit **Ramp** ohne eingestellten Rampenwinkel fährt entlang des ersten Schnitts mit 3 Grad nach unten, niemals steiler. Wo diese Rampe nicht passt, tritt eine Helix an ihre Stelle, und der Hinweis zur Werkzeugbahn nennt sie. Wo auch keine Helix passt, wird der Arbeitsgang mit namentlicher Meldung abgelehnt ("entry refused: no ramp at the default ramp angle and no helix fits" (Eintauchen abgelehnt: keine Rampe mit dem Standard-Rampenwinkel und keine Helix passt)); versuchen Sie einen kleineren Helixradius oder eine andere Art des Eintauchens. Das Eintauchen erfolgt niemals anstelle der Rampe senkrecht in massives Rohteil.

![Ausgewählter Arbeitsgang 2D-Tasche mit dem Parameterbereich Passes (Durchgänge) und mehrstufiger Werkzeugbahn der Tasche im Ansichtsfenster](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Zickzack-Werkzeugbahn einer 2D-Tasche mit breiter seitlicher Zustellung von vier Komma fünf Millimetern und grobem Abstand der Durchgänge](../../../images/guide/op-2d-stepover-before.png) *Vorher: Eine größere seitliche Zustellung (4.5 mm) setzt die Durchgänge weiter auseinander.*

![Zickzack-Werkzeugbahn einer 2D-Tasche mit feiner seitlicher Zustellung von eins Komma acht Millimetern und dichten Durchgängen auf der Bodenfläche](../../../images/guide/op-2d-stepover-after.png) *Nachher: Eine kleinere seitliche Zustellung (1.8 mm) legt die Durchgänge eng über die Bodenfläche.*

</div>

<div class="guide-pair">

![Waterline-Werkzeugbahn einer 2D-Tasche mit direktem senkrechtem Eintauchen gerade in die Bodenfläche der Tasche](../../../images/guide/op-2d-entry-before.png) *Vorher: Beim Eintauchen mit Plunge fährt das Werkzeug gerade entlang Z nach unten.*

![Waterline-Werkzeugbahn einer 2D-Tasche mit Eintauchen in einer Spirale, die allmählich in jede Taschentiefe hinabrampt](../../../images/guide/op-2d-entry-after.png) *Nachher: Das Eintauchen mit Helix fährt spiralförmig auf dem programmierten Radius nach unten.*

</div>

**Pass starts at** (Registerkarte Passes für die Durchgänge) legt fest, wo jede Ebene von Ringen beginnt. Es ist dieselbe Option wie bei 2D-Versatz:

- **Auto** schneidet die Ringe von der Mitte des Bereichs nach außen. Wenn der Bereich eine Insel hat und sein Außenrand ringsum außerhalb des Rohteils liegt, beginnt Auto am Außenrand, wie **Outside**. Dann trennt ein durchgehender Schnitt den Rohteilstreifen zwischen der Insel und der Rohteilkante nicht los.
- **Outside** beginnt am Außenrand des Bereichs und arbeitet nach innen. Bei einer Begrenzung Outside ist der Außenrand die Rohteilkante.
- **Inside** beginnt an der Insel oder an der Wand des Bauteils und arbeitet nach außen.

Nur die Ringstrategien (Waterline, Offset rings (Versatzringe)) haben eine Reihenfolge der Ringe. Bei Ringdurchgängen um ein Bauteil hebt ein Leerweg zwischen Ringen, der nicht auf Tiefe bleiben kann, auf die Ebene **Between passes** ab (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** hebt auf die Sicherheitshöhe ab, und **Retract plane** oder **Keep down** hebt auf die Ebene für den Rückzug ab, wobei der gruppierte Abhebe-Hinweis die Ebene nennt. Wenn Sie bei Waterline oder Offset rings **Helix**, **Ramp** oder **Plunge** zusammen mit **Inside** oder **Outside** wählen, bleibt diese Art des Eintauchens erhalten, und es wird eine beratende Warnung (`entry_not_recommended`) ausgegeben, die **Arc** empfiehlt. Zigzag-Zeilen und die Restmaterialbearbeitung behalten ihre eigene Reihenfolge und ihre früheren Leerwege. Wenn Sie dort Inside oder Outside einstellen, weisen die Hinweise zur Werkzeugbahn darauf hin, dass die Option nicht verwendet wird.

**Do not touch** gilt auch für die 2D-Tasche, einschließlich der Restmaterialbearbeitung. Wählen Sie unter **Geometry > Boundary > Boundaries** (Begrenzungen) **Pick protected** und wählen Sie Flächen des Modells oder Kantenketten aus. Wählen Sie **Done**, stellen Sie **Clearance** (Sicherheitsabstand) ein und wählen Sie **Apply**. Der Sperrbereich schützt die Schneiden, den Schaft und den Werkzeughalter bei Schnitten, beim Eintauchen, bei Leerwegen mit Keep-down, bei Leerwegen im Eilgang und beim abschließenden Abheben auf die Sicherheitshöhe. Der Sicherheitsabstand kommt als zusätzlicher Abstand zu **Stock to leave** hinzu. Ein Schnitt, für den kein sicherer Platz vorhanden ist, wird mit namentlicher Meldung abgelehnt; prüfen Sie das verbleibende Rohteil um die geschützten Elemente. Das MCP-Werkzeug `set_operation_do_not_touch` setzt denselben Schutz.

Eine geplante Eckenentlastung, die kein Durchgang erreichen kann, ist kein ausgeführter Schnitt. Die Hinweise zum Arbeitsgang bezeichnen die Ecke der Begrenzung: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Jede ausgelassene Ecke wird einmal genannt, auch über mehrere Ebenen hinweg. Das Material bleibt an dieser Ecke stehen. Prüfen Sie die Werkzeugbahn und ändern Sie bei Bedarf das Werkzeug, die Begrenzung oder die Wahl der Entlastung; generieren Sie neu und prüfen Sie das Ergebnis, bevor Sie es mit dem Postprozessor ausgeben.

**Entry positions (pre-drilled)** (Registerkarte Lead in / Lead out für Anfahrweg / Abfahrweg): Der Hover-Text des Schalters besagt, dass das Werkzeug beim Eintauchen gerade in eine vorgebohrte Bohrung aus einem früheren Bohr-Arbeitsgang dieser Aufspannung hinabfährt, wenn die Bohrung dem Werkzeug bis zu dieser Ebene Platz lässt; andere Ebenen behalten die darüber stehende Methode Entry zum Eintauchen.

**Warnung zur Passung des Werkzeugs beim Bearbeiten:** Wenn das Werkzeug einer 2D-Tasche keine Position innerhalb genau des Bereichs hat, den Generate schneiden wird (nach Abzug von Werkzeugradius und **Stock to leave**), warnt CamCraft schon beim Bearbeiten, statt auf eine Ablehnung beim Generieren zu warten. Derselbe Rat erscheint in der App auf der Registerkarte **Geometry** des Arbeitsgangs und als Feld `warning` auf oberster Ebene in den MCP-Antworten auf `add_operation`, `edit_operation`, `set_tool` und `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Die Änderung wird trotzdem übernommen und kann weiterhin rückgängig gemacht werden. Keine Warnung wird ausgegeben, wenn das Werkzeug passt (zum Beispiel bei einer Begrenzung **Outside**, die aus dem Luftschnitt heraus schneidet), wenn die Restmaterialbearbeitung aktiv ist oder wenn der Bereich des Generators beim Bearbeiten nicht aufgebaut werden kann (etwa bei einem geschwenkten 3+2-Koordinatensystem, einem gedrehten Werkstückkoordinatensystem (WCS) oder einer Skizzenkontur), sodass eine zulässige Tasche niemals aufgrund einer groben Schätzung eine Warnung erhält.

**Häufige Ablehnungen:** "pocket is narrower than the tool" (Tasche ist schmaler als das Werkzeug) (bei einem Band um ein Bauteil, dessen Quelle das Rohteil ist, nennt die Ablehnung das Rohteilband, den Werkzeugdurchmesser, das Aufmaß pro Wand und bei einem rechteckigen Band die minimale Seitenbreite und schlägt ein kleineres Werkzeug, eine größere Rohteilzugabe oder eine 2D-Kontur vor); "stepover leaves bands the tool cannot reach" (die seitliche Zustellung lässt Bänder stehen, die das Werkzeug nicht erreicht); eine Auswahl, die "projects to a line from above and bounds no area" (sich von oben auf eine Linie projiziert und keine Fläche begrenzt).

Die Arbeitsgänge Tasche, 2D Adaptive und 2D-Versatz können auch zwei offene Kanten eines Bauteils als Wände eines Bands verwenden. Der Umriss des Rohteils schließt seine Enden. Beide Wände müssen waagerecht auf derselben Höhe liegen und nebeneinander verlaufen, ohne sich zu kreuzen. **Extend past** verlängert die offenen Enden des Bands entlang der Wände, ohne es zu verbreitern. Bei einer Verlängerung von null hält die Werkzeugmitte um einen Radius innerhalb der Rohteilkante an; eine Verlängerung von mindestens einem Radius fährt diese Kante frei. Gemischte offene und geschlossene Auswahlen, mehrdeutige Bänder und die Werkzeugbegrenzung On oder Outside werden abgelehnt.

Eine U-förmige, nicht durchgehende Nut kann ihre Fläche am Grund (Bodenfläche) oder alle drei Randkanten verwenden. Die beiden Seitenwände und das geschlossene Ende definieren die Nut; der Umriss des Rohteils schließt ihre offene Mündung. **Extend past** öffnet diese Mündung über die Rohteilkante hinaus. Eine fehlende Wand, ungleiche Wandhöhen oder eine mehrdeutige Mündung werden abgelehnt.

**Arc turns at corners and links** versieht die Ecken der Taschenbearbeitungen mit Rundungen. Der optionale Wert **Arc radius** entspricht ohne Angabe dem Werkzeugradius. Ein angegebener Radius muss mindestens 0.01 mm betragen und darf nicht größer als der Werkzeugradius sein. Die Hinweise zur Werkzeugbahn melden das Material, das durch die Rundung in den Ecken stehen bleibt. Die Methode Trochoidal von Adaptive lehnt diese Option ab, weil ihre Schleifen die Bogenbewegung bereits liefern.

Mit **Rest machining** auf **Passes** kann ein kleineres Werkzeug abtragen, was das vorherige Schruppen übrig gelassen hat. Aktivieren Sie die Funktion, wählen Sie **Rest stock from > Previous operations** und dann **Apply**. CamCraft liest in jeder Schnitttiefe das Rohteilmaterial, das frühere Arbeitsgänge dieser Aufspannung übrig gelassen haben; die eingegebenen Bemaßungen des vorherigen Werkzeugs werden ausgeblendet. **Rest allowance** vergrößert den Restmaterialbereich, sodass er eine Überlappung mit dem früheren Schnitt hat. Schruppen Sie zum Beispiel eine Tasche mit einem 12-mm-Fräser und setzen Sie danach eine 6-mm-Pocket, um die verbleibenden Ecken auszuräumen. Generieren Sie das Programm in der Reihenfolge. Haben frühere Arbeitsgänge in diesen Tiefen nichts ausgeräumt, wird die ganze Tasche geschnitten; bleibt nichts übrig, meldet die Generierung "no rest material" (kein Restmaterial).

Die Restmaterialbearbeitung unterstützt Waterline, Offset rings und Zigzag; Auto verwendet Waterline. Die alte Strategie Pocket Adaptive wird abgelehnt. Fehlende oder veraltete frühere Werkzeugbahnen werden abgelehnt, und die Meldung nennt sie: "generate the program in order" (das Programm in der Reihenfolge generieren) oder "regenerate the program in order" (das Programm in der Reihenfolge neu generieren). Ein früherer unterdrückter Arbeitsgang mit einem aufgezeichneten Schnitt führt ebenfalls zur Ablehnung; heben Sie die Unterdrückung auf oder wählen Sie **Entered tool**. Diese Option vertraut den von Ihnen eingegebenen Bemaßungen, statt frühere Schnitte zu lesen. Restmaterial aus vorherigen Arbeitsgängen wird bei einer geschwenkten Tasche (Pocket) abgelehnt; heben Sie das Schwenken auf oder verwenden Sie Entered tool. Vorgebohrtes Eintauchen und Restmaterialbearbeitung lassen sich nicht kombinieren; schalten Sie eines davon aus.

**Ein Loch durch die Bodenfläche ist keine Insel.** Ein Loch, das durch die gewählte Bodenfläche einer Tasche hindurchgeht, wird überschnitten und bleibt nicht als Insel stehen: Eine Senkung über einer Durchgangsbohrung wird als Tasche mit einem Werkzeug bearbeitet, das in die Senkung passt, und bei einer Nut mit Löchern durch die Bodenfläche bleiben quer darüber keine Rippen stehen. **Detect pockets / slots** (und das MCP-Werkzeug `detect_pockets`) zählen nur die inneren Ringe als Inseln, bei denen Material über die Bodenfläche hinaus stehen bleibt, und führen die übrigen als `holes` auf.

**Eine offene Tasche wird über ihre offene Kante hinaus geschnitten.** Eine 2D Pocket auf einer gewählten Bodenfläche fährt über jede offene Kante hinaus, hinter der kein Material des Bauteils steht: Die Werkzeugmitte fährt um den halben Werkzeugradius über die Kante hinaus, sodass der Fräser sie um das Anderthalbfache des Radius überfährt und weder eine Haut entlang der Kante noch Material in den Ecken stehen lässt, wo eine Wand auf sie trifft. **Stock to leave** gilt nur für die Wände, nicht für die offene Kante. Eine geschlossene Tasche bleibt unverändert, ebenso ein Bereich, den Sie selbst mit **Boundaries** gezeichnet haben. Eine offene Ausklinkung, die etwas breiter als das Werkzeug ist, wird geschnitten; eine Ausklinkung, die schmaler als das Werkzeug ist, wird abgelehnt, und die Meldung nennt sie (ebenso eine offene gewählte Bodenfläche mit einer scharfen Innenecke von weniger als etwa 84 Grad). 3D Pocket wendet auf seine gewählten Flächen dieselbe Regel an.

<a id="pre-drilled-entry"></a>

### Vorgebohrtes Eintauchen

Ist **Entry positions (pre-drilled)** eingeschaltet, tauchen 2D Pocket, 2D Adaptive, 3D Pocket und Slot (Nut) senkrecht in eine Bohrung ein, die ein vor ihnen liegender Bohrer-Arbeitsgang derselben Aufspannung erzeugt hat. Jede andere Art lehnt den Schalter ab, und die Meldung nennt ihn. Die Bohrung wird nur verwendet, wenn Folgendes nachgewiesen ist:

- der Durchmesser der vorgebohrten Bohrung beträgt mindestens den Werkzeugdurchmesser plus 0.1 mm auf jeder Seite;
- das vom vorangehenden Programm übrig gelassene Rohteilmaterial ist unter der Werkzeugscheibe frei, bis hinunter zu der Ebene, in die eingetaucht wird;
- der Kegel der Bohrerspitze zählt nur dort, wo er breiter als die Scheibe ist.

Eine nicht nachgewiesene Bohrung wird nie als Luft gewertet. Wo keine Bohrung nachgewiesen ist (kein Bohrer-Arbeitsgang davor, ein zu dünner Bohrer, eine Bohrung, die oberhalb der Ebene endet, ein Werkzeug, das nicht über Mitte schneidet, eine 3+2-Stellung), bleibt die von Ihnen gewählte Methode zum Eintauchen bestehen, und ein Hinweis an der Werkzeugbahn nennt den Grund.

- **2D Pocket:** Verwendet wird die nachgewiesene Bohrung, aus der der Schnitt herausfahren kann; jede Ebene beginnt mit dem Eintauchen in diese Bohrung.
- **Slot:** Der Fahrweg durch die Nut wird an dem Punkt geteilt, der der Bohrung am nächsten liegt: Zuerst wird das Endstück vorwärts geschnitten, dann nach erneutem Eintauchen in die Bohrung das Anfangsstück rückwärts. Eine Nut mit gerundeter Bodenfläche (ein **Floor radius** über 0) wertet die Bohrungen noch nicht aus und meldet dies unter Nennung des Grundes.
- **2D Adaptive:** Der Plan Spiral wächst von der Bohrung aus, mit der Werkzeugscheibe als seiner Bohrung, und jede Ebene beginnt mit dem Eintauchen in diese Bohrung, ohne Helix und ohne Rampe. Dafür sind eine bis zur letzten Schnittebene nachweislich offene Bohrung, eine Mitte mindestens 0.05 mm innerhalb des Bereichs der Fräsermitte, ein über Mitte schneidendes Werkzeug und **Pass starts at** Auto erforderlich. Die Restmaterialbearbeitung, die Methode Trochoidal und **Do not touch**-Elemente werten Bohrungen noch nicht aus, und jedes davon meldet dies in einem Hinweis.
- **3D Pocket:** Bei der einfachen Ebenenfolge beginnt jede Ebene mit dem Eintauchen in eine Bohrung, die bis zur Arbeitsebene dieser Ebene offen ist, deren Mitte innerhalb des Bereichs der Fräsermitte der Ebene liegt und von der aus eine Sehne innerhalb dieses Bereichs den Plan erreicht, ohne einen geplanten Durchgang zu kreuzen. **Pass starts at** Inside oder Outside sowie die Ebenen, die ein HSM-Plan bedient, behalten ihr eigenes Eintauchen.

**Ein eingegebener Punkt zum Eintauchen (2D Pocket).** Eine Bohrung, die kein Bohrer-Arbeitsgang erzeugt hat, kann von Hand angegeben werden, über MCP `edit_operation` mit `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` und `hole_exists`). Der Punkt wird nur mit der ausdrücklichen Wahl `hole_exists: true` angenommen, die besagt, dass die Bohrung wirklich vorhanden ist, und nur bei einem 2D Pocket mit eingeschaltetem vorgebohrtem Eintauchen. Ohne diese Wahl, bei einer anderen Art oder mit einer unbrauchbaren Zahl wird er abgelehnt, und die Meldung nennt ihn. Beim Generieren wird der Punkt unter Angabe der Zahlen abgelehnt, wenn der Durchmesser kleiner als der Werkzeugdurchmesser plus 0.1 mm auf jeder Seite ist, wenn seine Mitte außerhalb des Bereichs liegt, den die Tasche schneidet, wenn `bottom_z` oberhalb des tiefsten Schnitts liegt, wenn die Tasche in 3+2-Stellung liegt oder wenn seine Eintauchsäule in einen Sperrbereich von **Do not touch** hineinreicht. Ein Punkt, der die Prüfung besteht, kommt zu den Bohrungen der vorangehenden Bohrer-Arbeitsgänge hinzu; die Werkzeugbahn hat einen Hinweis, der den Punkt nennt und besagt, dass er auf Ihrer Wahl beruht, weil kein Arbeitsgang ihn nachweist. Wird der Punkt bearbeitet, ist die Werkzeugbahn veraltet.

## 2D Adaptive

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Ansicht von oben: schleifenförmige Taschendurchgänge mit kleinem radialem Eingriff.](../../../operation-paths.svg#Adaptive2D)

**Zweck:** Schruppen einer Tasche mit konstanter seitlicher Belastung des Werkzeugs, sodass es tiefer und schneller arbeiten kann, als es eine feste seitliche Zustellung erlaubt. Wählen Sie diesen Arbeitsgang statt Pocket bei harten Werkstoffen oder tiefem Schruppen; er nutzt die Mechanik von Pocket, wobei der Abstand durch die Belastung bestimmt wird.

**Auswahl:** wie bei Pocket (Tasche). Bei einem DXF-Profil gelten die Auswahlregeln und Ablehnungen von 2D Pocket.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Durchgänge | Optimale Last (% von D) | etwa 14.6 |
| Durchgänge | Stock to leave (Aufmaß) | 0 |
| Höhen | Stepdown (Schnitttiefe) | 5 |
| Anfahrweg / Abfahrweg | Entry (Eintauchen) | Helix, Radius 1 |

Adaptive und Offset rings legen den Abstand ihrer Durchgänge durch **Optimal load** x Werkzeugdurchmesser fest, nicht durch eine seitliche Zustellung. Ein MCP- oder Skriptaufruf, der ein `stepover` für 2D Adaptive oder für eine 2D- oder 3D-Tasche (Pocket) mit Adaptive oder Offset rings angibt, wird abgelehnt, und die Meldung nennt den Parameter: Setzen Sie `optimal_load` (seitliche Zustellung / Werkzeugdurchmesser, höchstens 0.5) und lassen Sie `stepover` weg. Eine seitliche Zustellung, die ein früherer Aufruf gespeichert hat, wird nicht abgelehnt.

Das Eintauchen per Helix wird so flach gehalten, dass die erste Runde danach innerhalb der Lastgrenze des Planers bleibt. Eine größere Steigung wird auf diese Grenze beschränkt, und die Werkzeugbahn meldet dies ("adaptive: helix pitch held at ... mm", also: Steigung der Helix begrenzt). Wenn die Grenze mehr Windungen verlangt, als der Postprozessor für eine Helix ausgeben kann, wird die Tasche abgelehnt, und die Meldung nennt sie; verwenden Sie das Eintauchen per Rampe oder senkrechtes Eintauchen oder eine tiefere Ebene.

Die Trochoidal-Nachräumdurchgänge von 2D und 3D Adaptive werden gegen die Grenze für den Eingriff geprüft. Überschreitet ein Nachräumdurchgang diese Grenze, geht der Durchgang selbsttätig in Stufen in die Tiefe, und die Werkzeugbahn zeigt eine benannte Hinweiswarnung.

Ist **Entry positions (pre-drilled)** eingeschaltet, kann der Plan Spiral an einer nachgewiesenen Bohrung eines früheren Bohrer-Arbeitsgangs der Aufspannung beginnen; siehe [Vorgebohrtes Eintauchen](#pre-drilled-entry).

**Method** wählt Spiral oder Trochoidal. Trochoidal folgt den Mittellinien der Tasche, einschließlich paralleler Zweige um Inseln herum, und räumt danach die Ecken nach. Mit **Method = Trochoidal** erscheinen diese zusätzlichen Bedienelemente:

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Durchgänge | Max engagement (maximaler Eingriff) | 90 Grad; der Vorwärtsschritt wird verkleinert, um diese Grenze einzuhalten |
| Durchgänge | Loop width (Schleifenbreite) | Der gesamte verfügbare Platz; optional den von den Schleifenmitten überstrichenen Streifen begrenzen |
| Durchgänge | Return (Rückweg) | Auto: ein Microlift von 0.3 mm, wenn die Sicherheitshöhe es zulässt, sonst Retract (Rückzug) |
| Durchgänge | Microlift-Höhe | 0.3 mm, wenn Microlift gewählt ist |
| Feeds (Vorschübe) | Return feed (Vorschub für den Rückweg) | Schnittvorschub; optional einen anderen Vorschub angeben |

Max engagement (maximaler Eingriff) muss über 0 liegen und darf höchstens 180 Grad betragen. Eine angegebene Schleifenbreite muss positiv sein; der verfügbare Kanal begrenzt ihre tatsächliche Breite. Ein Microlift oberhalb der Sicherheitshöhe wird abgelehnt. Wählen Sie Retract (Rückzug), wenn der Rückweg höher ansteigen muss. Diese Bedienelemente gelten nicht für Spiral.

**Pass starts at** (Registerkarte Passes) legt fest, wo jede Ebene beginnt. Es ist dieselbe Option wie bei 2D Offset:

- **Auto** ist der Plan, den 2D Adaptive schon immer geschnitten hat.
- **Outside** beginnt an der Außenkante des Bereichs und arbeitet nach innen. Wo der Bereich über die Rohteilkante hinausreicht und Platz für ein Eintauchen im Leerschnitt bietet, zerspant der adaptive Plan den Streifen vom Leerschnitt aus nach innen und endet an der Wand des Bauteils. Wo das nicht der Fall ist (zum Beispiel bei einer Eingrenzung Outside, die dort endet, wo das Werkzeug das Rohteil berührt, oder bei einer geschlossenen Tasche), zerspanen Offset rings den Bereich von seiner Außenkante nach innen, und die Hinweise des Arbeitsgangs sagen dies.
- **Inside** beginnt in der Mitte einer Tasche ohne Inseln und wächst nach außen bis zu ihrer Wand (der adaptive Plan). Ein Bereich mit Inseln oder einem Bauteil darin wird mit Offset rings von der Wand der Insel oder des Bauteils aus nach außen zerspant, und die Hinweise sagen dies.

Die Methode Trochoidal (trochoidal) hat keine Reihenfolge der Ringe: Sie lehnt Inside und Outside ab.

**Do not touch** (Registerkarte Geometry, **Boundaries**): wie bei 2D Offset, bei beiden Methoden. 2D Adaptive plant einen Bereich für alle Ebenen, daher deckt seine Sperrzone jede Ebene von der Bodenfläche bis zur Sicherheitshöhe ab. Neben einem geschützten Objekt, das niedriger ist als die Oberkante des Schnitts, lässt es mehr Rohteil stehen als 2D Offset, das Ebene für Ebene sperrt.

**Häufige Ablehnungen:** wie bei Pocket. Bei **Method = Trochoidal** (trochoidal) ein anderer Wert von **Pass starts at** als Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Beispielfälle**

Noch kein Katalogfall.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Ansicht von oben auf konzentrische versetzte Durchgänge (Versatz) in einer Tasche.](../../../operation-paths.svg#Offset2D)

**Zweck:** Schruppen einer Tasche in konzentrischen Ringen von der Begrenzung nach innen mit fester seitlicher Zustellung. Wählen Sie diese Operation statt Adaptive, wenn ein gleichmäßiges Muster mit konstantem Versatz statt einer konstanten Last gewünscht ist.

**Auswahl:** wie bei Pocket. **Einstellungen:** seitliche Zustellung 3, Schnitttiefe 5, Aufmaß 0, Eintauchen Helix mit Radius 1.

Bei einem DXF-Profil übernimmt 2D Offset dieselben Auswahlen wie 2D Pocket.

**Bekanntes Problem in 0.26.0:** **Inside** und **Outside** bei 2D Offset können rampenförmige lineare Schnitte und Abhebebewegungen anstelle der vorgesehenen ebenen Ringe erzeugen. Prüfen Sie diese Werkzeugbahnen vor dem Ausgeben mit dem Postprozessor; verwenden Sie **Auto**, falls dies den Auftrag betrifft. Dieser Versionshinweis gilt, bis ein Build mit den Korrekturen ausgeliefert wird.

**Pass starts at** (Registerkarte Passes) legt fest, wo jede Ebene beginnt:

- **Auto** zerspant die Ringe einer geschlossenen Tasche von der Mitte des Bereichs nach außen. Dies ist die Reihenfolge, in der 2D Offset schon immer geschnitten hat. Um ein Bauteil herum wählt **Auto** Inside oder Outside (siehe unten).
- **Outside** beginnt an der Außenkante des Bereichs und arbeitet nach innen. Jeder Ring liegt eine seitliche Zustellung weiter innen als der Ring davor. Die Wand des Bauteils kommt zuletzt. Bei einer Eingrenzung Outside ist die Außenkante die Rohteilkante: Jede Ebene beginnt außerhalb des Rohteils und endet an der Wand des Bauteils. Verwenden Sie dies, um Nuten in voller Werkzeugbreite im Rohteil zu vermeiden.
- **Inside** beginnt an der Wand des Bauteils oder der Insel und arbeitet nach außen. Jeder Ring folgt den Wänden, und die Außenkante kommt zuletzt.
- Wo die Versatzringe zweier Ausbuchtungen zusammenlaufen, schneiden die Ringe an der Vereinigungsstelle keinen Durchgang in voller Breite mehr.
- Manche Schnitte nehmen weiterhin die volle Werkzeugbreite. Die Werkzeugbahn zeigt dann eine Warnung **Pass start**, die den Fall benennt:
  - **Outside** bei einer geschlossenen Tasche: Der erste Ring verläuft entlang der Wand der Tasche.
  - **Inside** bei einer Eingrenzung Outside: Der erste Ring verläuft entlang der Wand des Bauteils.
  - **Inside** um eine Insel herum: Der erste Ring verläuft entlang der Wand der Insel.
  - Eine Stelle, die schmaler ist als das Werkzeug plus eine seitliche Zustellung, oder Rohteil, bis zu dem die Startkante nicht reicht.
- Material in einem Loch (die Bohrung eines hohlen Zapfens, das Rohteil innerhalb eines ringförmigen Bauteils) beginnt an seiner eigenen Kante. Bei **Inside** gibt es kein Loch, von dem aus begonnen werden kann. Daher wird es von der Mitte nach außen zerspant, so wie **Auto** es schneidet, und ein Hinweis sagt dies.
- Wenn die Ringe von der Startseite aus Material stehen lassen würden, wird dieser Bereich stattdessen in der Reihenfolge von **Auto** geschnitten, und eine Warnung **Pass start** gibt an, wie viel Fläche die Ringe stehen gelassen hätten.

Wo der Bereich um ein Bauteil herumführt (eine Eingrenzung Outside), schneiden Auto, Inside und Outside dieselben Ringe. Die Ringe sind Versätze des Bauteils, beschnitten auf den Bereich, den die Werkzeugmitte erreichen kann. Wo sich die Ringe von zwei Seiten des Bauteils vereinigen, zerspanen Füllringe mit kleinerem Schritt den Streifen dazwischen. Die Wahl ändert nur die Startseite und die Reihenfolge der Ringe:

- **Inside** schneidet zuerst die Wand des Bauteils und arbeitet nach außen.
- **Outside** schneidet dieselben Ringe in umgekehrter Reihenfolge. Die Außenkante kommt zuerst und die Wand des Bauteils zuletzt. Kein Ring hält an der Wand des Bauteils an.
- **Auto** wählt Outside, wenn das Rohteil bekannt ist und die Außenkante des Bereichs ringsum im Leerschnitt liegt. In jedem anderen Fall wählt es Inside.

Jeder Schnitt in voller Werkzeugbreite wird an der Werkzeugbahn benannt. Lesen Sie diese Hinweise, bevor Sie den Postprozessor ausführen.

**Start** und **Exit** (Gruppe Entry and exit) legen fest, wo jede Ebene eintritt und austritt. Klicken Sie auf **Type X Y** und geben Sie X und Y in Modellkoordinaten ein, oder klicken Sie auf **Pick start** oder **Pick exit** und dann in das Ansichtsfenster.

- Der erste Ring jeder Ebene beginnt an seinem Punkt, der dem Startpunkt am nächsten liegt. Ein Eintauchen, eine Helix oder eine Rampe geht dort nach unten. Ein Eintauchen mit Arc geht im Leerschnitt außerhalb des Rohteils nach unten, und sein Bogen trifft dort auf den Ring. **Pass starts at** wählt, welcher Ring der erste ist.
- Der letzte Ring jeder Ebene läuft weiter bis zu seinem Punkt, der dem Punkt für den Werkzeugaustritt am nächsten liegt, und das Werkzeug hebt dort ab.
- Ein Punkt kann bis zu 1.5 Werkzeugdurchmesser von seinem Ring entfernt sein. Ein weiter entfernter Punkt oder ein Eintauchen, das dort nicht passt, wird abgelehnt, und die Meldung nennt das Betroffene beim Namen. Der Punkt wird nicht verschoben.
- Ein geschwenktes (3+2) 2D Offset übernimmt diese Punkte nicht.

**Approach distance** (Registerkarte **Lead in / Lead out**, Gruppe **Approach**) gilt, wenn **Pass starts at** auf **Inside** oder **Outside** steht. Es ist der Abstand außerhalb der Rohteilkante, in dem das Werkzeug im Leerschnitt auf die Schnitttiefe nach unten geht, bevor es zum ersten Schnitt hineinfährt. Der Standardwert ist 2 mm, und null ist zulässig. Die Zeile ist bei Auto ausgeblendet. 2D Pocket und 2D Adaptive haben dieselbe Zeile. Eine Änderung ist ein einzelner Rückgängig-Schritt, und die Projektdatei behält den Wert. Agenten setzen ihn als `links.approach.approach_distance` mit `edit_operation` oder `add_operation`. Ein negativer Wert wird abgelehnt, und die Meldung nennt ihn beim Namen: "the approach distance outside the stock must be zero or a positive length in mm" (der Anfahrabstand außerhalb des Rohteils muss null oder eine positive Länge in mm sein).

**Ringverbindungen in der Ebene und benannte Abhebebewegungen:** Bei Durchgängen mit Waterline und Offset rings um ein Bauteil herum (bei 2D Offset, 2D Pocket und dem Rückfall von 2D Adaptive auf Ringe), bei denen **Pass starts at** auf **Inside**, **Outside** oder **Auto** steht, bleiben die Ringe auf Tiefe und werden in der Schnittebene verbunden. Wo bei **Inside** und **Outside** die Rohteilkante nahe an einer gekrümmten Wand des Bauteils liegt, liest CamCraft die Wand des Bauteils als eine einzige Wand (mit einer Begrenzungstoleranz von 10 um, die Unterschiede beim Abflachen von Bögen auf beiden Seiten abdeckt), statt winzige Wandstücke abzuspalten; so wird vermieden, dass das Werkzeug über das Bauteil hinweg zu winzigen Stücken abhebt und dort in Material eintaucht. CamCraft weist entweder eine gerade Sehne im Vorschub durch Leerschnitt oder bereits zerspantes Material nach oder einen Weg entlang der Kante des Bereichs innerhalb von **Max stay-down distance**, der nicht in voller Werkzeugbreite schneidet. Das Werkzeug hebt nur ab, wenn keine Verbindung in der Ebene nachgewiesen werden kann, und folgt dabei **Lead in / Lead out > Linking > Between passes**: Es hebt auf die Sicherheitshöhe ab, wenn **Between passes** auf **Clearance plane** steht, oder auf die Rückzugsebene, wenn **Between passes** auf **Retract plane** oder **Keep down** steht. Die Abhebebewegungen werden nach Grund und Ebene gruppiert. Jede Gruppe fügt einen Hinweis hinzu, der die Ebene (`the tool lifted to the clearance height` oder `the tool lifted to the retract plane`), die Anzahl der Abhebebewegungen, die Position der ersten Abhebebewegung und den Grund nennt (Verlassen des freien Bereichs, Treffen einer Spannvorrichtung Do not touch, Kreuzen eines geplanten Schnitts, Schneiden von noch nicht zerspantem Rohteil in voller Werkzeugbreite, Überschreiten des maximalen Abstands beim Untenbleiben oder kein zertifizierter Bereich). Geschlossene Taschen, Zigzag-Zeilen und Spiralen von Adaptive behalten ihre bisherigen Verbindungen.

**Arc-Eintauchen im Leerschnitt:** Bei Ringdurchgängen um ein Bauteil mit **Pass starts at** auf **Inside** oder **Outside** (oder **Auto**, sobald aufgelöst) ergibt die Wahl **Entry > Type = Arc** ein **Arc**-Eintauchen, das im Leerschnitt um Werkzeugradius plus **Approach distance** außerhalb des Rohteilquaders eintaucht, im Vorschub auf Schnitttiefe fährt und sich in der Schnittebene mit einem tangentialen G17-Bogen auf den ersten Ring bewegt. **Arc radius** ist standardmäßig der Werkzeugdurchmesser (`Auto`) und **Arc sweep** standardmäßig 90 Grad (`Auto`, bis zu 90 Grad); passt der Nennradius nicht, versucht CamCraft bis zu vier aufeinanderfolgende Halbierungen und fügt einen Hinweis hinzu, wenn es einen kleineren Radius verwendet. Der Nennradius und diese vier kleineren Radien ergeben höchstens fünf Versuche. Passt bei **Outside** mit **Arc** kein Eintauchen im Leerschnitt, lehnt die Erzeugung ab und nennt den Fall in der Meldung (`entry refused: no air room for an Outside entry...`), statt auf eine Helix oder Rampe auszuweichen; beim Wiedereintritt nach einem Abheben auf Material versucht sie zuerst einen Anfahrweg im Leerschnitt, dann das Eintauchen auf die in dieser Tiefe bereits geschnittene Bodenfläche, und lehnt mit Nennung des Falls ab, wenn beides nicht passt. Der Platz für den Leerschnitt richtet sich nach der gesamten Silhouette des Rohteils in Werkzeugrichtung, sodass auch ein dünner Flansch eines Modell-Rohteils zählt: 2D Offset und ein 2D Adaptive, das auf seine Ringe zurückfällt, fahren nie durch ihn hindurch nach unten. Wo kein Anfahrweg aus dem Leerschnitt das Bauteil hinter dem Flansch erreicht, wird die Ebene abgelehnt, und die Meldung nennt dies ("no air room for an Outside entry"). Ein einseitiger Flansch, der breiter als der Körper ist, wird für **Outside** abgelehnt, und ein 2D Offset auf **Auto** nahe einem solchen Flansch lehnt ebenfalls ab, ohne auf Inside auszuweichen. Passt bei **Inside** mit **Arc** kein Eintauchen im Leerschnitt, verwendet CamCraft ersatzweise eine benannte Helix oder Rampe (Hinweiswarnung `entry_stand_in`) oder lehnt mit Nennung des Falls ab, wenn beides nicht passt.

**Warnung vor ersatzweisem Eintauchen:** Passt bei 2D Pocket und den anderen planaren Bearbeitungen mit gestaffelten Ebenen das gewählte Eintauchen (Helix, Rampe oder Bogen) auf einer Ebene nicht, tritt an seine Stelle ein axiales Eintauchen mit dem Eintauchvorschub. Der Arbeitsgang trägt dann eine Hinweiswarnung (`stand_in_dive` über MCP), die die Ebenen zählt und die erste Bewegung nennt; die Hinweise zur Werkzeugbahn nennen, wo jedes Eintauchen ins Material geht. Zuvor stand dies nur in den Hinweisen. Der Postprozessor wird nicht gesperrt, weil der Schnitt weiterhin verifiziert ist. Verwenden Sie einen kleineren Helixradius, Rampenwinkel oder Bogenradius oder einen breiteren Bereich, damit das gewählte Eintauchen passt, und ein Werkzeug, das zum Eintauchen geeignet ist, wenn Sie den Ersatz beibehalten.

**Automatischer Wechsel zu Arc bei 2D Offset:** Wird **Pass starts at** von **Auto** auf **Inside** oder **Outside** geändert, während **Entry > Type** noch auf der Voreinstellung **Helix** steht, stellt sich **Entry** automatisch auf **Arc** um, wenn Sie **Apply** oder **Generate** wählen (ein einziger Undo-Schritt stellt sowohl **Auto** als auch **Helix** wieder her). Derselbe Wechsel gilt bei MCP `add_operation` und `edit_operation`, wenn `"entry"` weggelassen wird. CamCraft behält das von Ihnen gewählte Eintauchen bei, wenn `"entry"` im selben MCP-Aufruf ausdrücklich gesetzt ist, wenn ein Schnittrezept angewendet wird, wenn bereits **Plunge** oder **Ramp** gewählt war, wenn Sie zu **Auto** zurückwechseln oder wenn Sie nach dem Wechsel zu **Inside** oder **Outside** erneut **Helix** auswählen.

**Ausdrücklich gewähltes Eintauchen mit Helix, Ramp oder Plunge:** Alle vier Arten des Eintauchens (**Plunge**, **Ramp**, **Helix** und **Arc**) bleiben unter **Lead in / Lead out > Entry > Type** wählbar. Wenn **Pass starts at** auf **Inside** oder **Outside** steht und Sie **Helix**, **Ramp** oder **Plunge** beibehalten, führt CamCraft das gewählte Eintauchen wie gewählt aus (es gibt kein automatisches Ausweichen auf eine Rampe in Sackgassen), zeigt die Arc-Empfehlung direkt unter **Type** auf der Seite **Lead in / Lead out** von **2D Offset** an und gibt bei der Erzeugung eine nicht blockierende Hinweiswarnung aus (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Der Postprozessor wird wegen dieser Hinweiswarnung nicht gesperrt, sobald der Schnitt verifiziert ist.

**Do not touch** (Registerkarte Geometry, **Boundaries**): Wählen Sie Flächen oder Kantenketten aus, die vor jedem Schnitt, jedem Eintauchen, jeder Rampe, jeder Helix, jeder Keep-down- und jeder Eilgang-Verbindung geschützt werden sollen, und zwar gegenüber der gesamten Werkzeugbaugruppe (Schneidenteil, Schaft und Werkzeughalter). **Clearance** legt zusätzlich zu **Stock to leave** einen weiteren 3D-Abstand fest. Geschützte Flächen und Kanten bleiben im Ansichtsfenster hervorgehoben, solange der Arbeitsgang ausgewählt ist.

**Inkompatible Dateiänderung:** Geschützte Arbeitsgänge erfordern die Projektformatversion 73. Ein älterer Build, der nur Version 72 oder früher unterstützt, lehnt die neuere Datei ab. Er kann sie nicht öffnen und den Schutz dabei ignorieren. Ältere Projekte werden ohne geschützte Auswahl geladen. Bewahren Sie eine ältere Kopie auf, falls Sie zu einem älteren Build zurückkehren müssen.

**Häufige Ablehnungen:** wie bei Pocket; die Auswahl eines Elements, das bereits in der Bearbeitungsauswahl oder in der Include-Begrenzung des Arbeitsgangs enthalten ist; oder wenn um ein geschütztes Element kein sicherer Platz zum Schneiden bleibt.

## Nut

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Ansicht von oben auf gerade Durchgänge zwischen den Endpunkten der Nut.](../../../operation-paths.svg#Slot)

**Für:** eine gerade Nut mit vorgegebener Breite zwischen zwei Punkten. Die Nut wird eingegeben oder aus geeigneter ausgewählter Nutgeometrie vorbelegt; **Detect pockets / slots** kann eine entlang der Mittellinie einer erkannten Nut erzeugen.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Geometrie | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometrie | Slot width (Nutbreite) | 4 |
| Geometrie | Extend past A (über A hinaus verlängern) / Extend past B (über B hinaus verlängern) | 0 / 0 |
| Geometrie | Floor radius (Bodenflächenradius) | 0 (ebene Bodenfläche) |
| Durchgänge | Stepover / Stock to leave (Seitliche Zustellung / Aufmaß) | 3 / 0 |
| Durchgänge | Pass starts at (Durchgang beginnt bei) | Auto (fest) |
| Höhen | Stepdown (Schnitttiefe) | 5 |
| Anfahrweg / Abfahrweg | Entry (Eintauchen) | Plunge (Eintauchen), Helixradius 1 |

Slot schneidet in jeder Tiefe einen durchgehenden Durchgang. Er folgt der Mittellinie der Nut, wenn die Schnittbreite dem Werkzeugdurchmesser entspricht. Ein breiterer Schnitt verbindet die Zeilen und endet mit einem Umlauf entlang der Wände.

**Gekrümmte Mittellinie aus einer DXF-Kontur.** Wählen Sie eine offene Kette aus Linien und tangentialen Bögen. Die Nutenden werden aus den Kettenenden vorbelegt, und die eingegebene Breite bleibt bestehen. Slot und Trochoidal slot folgen der Kette, und der Bearbeitungsbereich ist der Kanal, den die Breite entlang der Kette überstreicht. Folgende Fälle werden abgelehnt, und die Meldung benennt sie: eine scharfe Ecke in der Kette ("the picked centerline has a sharp corner"), ein Bogen, der enger als die halbe Nutbreite ist ("the picked centerline bends at a radius of ..."), und eine Nut, die schmaler als das Werkzeug ist. Bei einer gekrümmten Mittellinie sind Endverlängerungen, eine runde Bodenfläche, die Auswahl von Start oder Werkzeugaustritt, ein vorgebohrtes Eintauchen und Bogenwenden an den Zeilenenden noch nicht verfügbar. In einer Biegung kann Trochoidal slot Schleifen ablehnen, die den gesamten Kanal ausfüllen ("the centre line turns too tightly for loops this wide"): Stellen Sie eine Schleifenbreite ein, die etwas unter der Kanalbreite liegt.

Aktivieren Sie auf **Passes** die Option **Arc turns at row ends**, um die Ecken abzurunden, an denen sich die Zeilen der Nut verbinden. **Arc radius = tool radius** ist die automatische Einstellung. Deaktivieren Sie sie, um einen **Arc radius** einzugeben. Eine Nut mit nur einer Zeile hat keine Wende, die abgerundet werden könnte. Lesen Sie bei breiteren Nuten in den Hinweisen zur Werkzeugbahn nach, welches Material durch das Abrunden stehen bleibt.

Bei Face, 2D Contour und Slot sind Bogenwenden standardmäßig deaktiviert. Ein ausdrücklich angegebener Radius muss mindestens 0.01 mm und darf höchstens so groß wie der Werkzeugradius sein.

Die Felder A und B befinden sich auf der Registerkarte Geometry in einem eigenen Abschnitt **Manual**; Slot width (Nutbreite) und die Zeilen für die Verlängerungen liegen außerhalb davon. Solange die Registerkarte Geometry des Arbeitsgangs geöffnet ist, nichts ausgewählt ist und Properties sichtbar ist, markiert das Ansichtsfenster A und B mit Kreuzen und zeichnet die Linie zwischen ihnen. Die Markierungen folgen jeder Änderung, noch bevor Sie Apply wählen. Sie dienen nur der Anzeige; die übernommene Änderung ist die Parameteränderung, die rückgängig gemacht werden kann.

**Prüfung von Breite und Aufmaß beim Bearbeiten:** Eine Änderung von **Slot width**, **Stock to leave** oder **Floor radius** prüft beim Übernehmen der Änderung (in der App mit **Apply** und über MCP `edit_operation`), ob das Werkzeug passt, und lässt das Dokument unverändert, wenn das Werkzeug nicht passen kann. Der verfügbare Platz ist `width - 2 * stock_to_leave`; ein Schnitt über die volle Breite auf der Mittellinie, bei dem der Werkzeugdurchmesser diesem Platz entspricht, ist zulässig, und jedes breitere Werkzeug wird mit einer Meldung abgelehnt, die es benennt (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less` oder `no tool fits - make the stock to leave smaller`, wenn `width - 2 * stock_to_leave <= 0`). Das Bearbeiten nicht damit zusammenhängender Felder wie Vorschübe oder Höhen einer vorhandenen schmalen Nut gelingt weiterhin, sodass ältere Arbeitsgänge bearbeitbar bleiben.

**Häufige Ablehnungen:** "slot is narrower than the tool" (die Nut ist schmaler als das Werkzeug); "slot width must be positive" (die Nutbreite muss positiv sein); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (das Werkzeug ist zu breit für die Nut: ein schmaleres wählen).

**Floor radius** erzeugt eine Nut mit rundem Grund (eine Radiusnut), deren Schnitt mit einem Kugelkopf-Schaftfräser erfolgt. Null bedeutet eine ebene Bodenfläche. Bottom Z ist der tiefste Punkt der runden Bodenfläche: Die Kugelspitze erreicht ihn auf der Mittellinie, und der Kugelmittelpunkt liegt einen Kugelradius darüber. Ein Bodenflächenradius gleich dem Kugelradius ergibt in jeder Tiefe einen Durchgang entlang der Mittellinie. Ein größerer Bodenflächenradius ergibt Zeilen, deren Abstand höchstens **Stepover** beträgt. Eine Zeile liegt immer auf der Mittellinie, und die Zeilen auf beiden Seiten sind spiegelbildlich dazu. Der Schnitt jeder Zeile reicht bis zu der Tiefe, in der die Kugel die Bodenfläche berührt, und zwischen den Zeilen hebt das Werkzeug auf die Sicherheitshöhe ab. Eine kleinere seitliche Zustellung hinterlässt eine geringere Rautiefe auf der Bodenfläche. **Stock to leave** bleibt an den Wänden und auf der runden Bodenfläche stehen, gemessen senkrecht zur Bodenfläche.

An den beiden Enden läuft jede Zeile in ihrer vollen Tiefe bis zur runden Stirnwand. Der runde Querschnitt setzt sich daher bis zur Stirnwand fort: Das Ende der Bodenfläche ist keine rotierte (kugelförmige) Form. Verwenden Sie einen 3D-Arbeitsgang, wenn das Bauteil ein kugelförmiges Ende benötigt.

Abgelehnt, wobei die Meldung den Fall benennt: ein Kugelkopf-Schaftfräser auf einer ebenen Bodenfläche (die Ecken der Bodenfläche bleiben ungeschnitten), ein flacher Schaftfräser oder Torusfräser auf einer runden Bodenfläche, ein Bodenflächenradius, der kleiner als der Kugelradius ist, ein Bodenflächenradius, der kleiner als die halbe Nutbreite ist, und eine Nut, die für ihre runde Bodenfläche zu flach ist.

Ist **Entry positions (pre-drilled)** eingeschaltet, erfolgt bei Nut das Eintauchen in eine Bohrung, die ein in derselben Aufspannung davor liegender Arbeitsgang mit dem Bohrer nachweislich offen gemacht hat; andernfalls bleibt die von Ihnen unter Entry (Eintauchen) verlangte Methode bestehen, und ein Hinweis nennt den Grund. Siehe [Vorgebohrtes Eintauchen](#pre-drilled-entry).

**Extend past A** und **Extend past B** führen den Durchgang über das jeweilige Ende hinaus, entlang der Länge der Nut. Die Werte müssen endlich und dürfen nicht negativ sein. Die Verlängerungen durchlaufen weiterhin die Bauteilprüfungen. Eine Verlängerung in Material, das stehen bleiben soll, blockiert die Ausgabe durch den Postprozessor.

## Trochoidale Nut

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Ansicht von oben auf überlappende Schleifen, die entlang einer Nut fortschreiten.](../../../operation-paths.svg#TrochoidalSlot)

**Für:** eine Nut, die breiter als das Werkzeug ist und mit kleinen schleifenförmigen Durchgängen ausgeräumt wird, die den Eingriff des Werkzeugs gering halten. Wählen Sie diesen Arbeitsgang anstelle von Nut bei hartem Material oder wenn ein Schnitt beim Nutenfräsen in voller Breite das Werkzeug überlasten würde.

**Geometrie:** wird wie bei Nut eingetippt.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Geometrie | A / B | (-20, 0) / (20, 0) |
| Geometrie | Slot width (Nutbreite) | 16 |
| Geometrie | Loop width (Schleifenbreite) | Der gesamte Platz (die Breite abzüglich des Werkzeugs) |
| Höhen | Stepdown (Schnitttiefe) | 5 |
| Durchgänge | Forward step (Vorwärtsschritt) | 1 |
| Durchgänge | Max engagement (maximaler Eingriff) | 90 deg |
| Durchgänge | Return (Rückweg) | Microlift, Höhe 0.3 (oder Retract (Rückzug)) |
| Durchgänge | Smoothing radius (Glättungsradius) | 1 |
| Durchgänge | Pass starts at (Durchgang beginnt bei) | Auto (fest) |
| Feeds (Vorschübe) | Return feed (Vorschub für den Rückweg) | 2 x der Schnittvorschub |

In jeder Tiefe stellt das Werkzeug eine Bohrung zum Eintauchen her und führt überlappende Schleifen als Schnitt entlang der Nut aus. Bei einem Microlift-Rücklauf fährt das Werkzeug den soeben geschnittenen Bogen auf einem etwas höheren Z zurück. Der Schnitt schreitet in dieser Abfolge voran, sodass jede Schleife von Material aus beginnt, das der vorhergehende Schnitt ausgeräumt hat.

**Der längste Vorwärtsschritt.** Zwischen zwei Schleifen bleibt eine kleine Rautiefe an der Wand stehen, und der Spalt von der Eintauchbohrung zur ersten Schleife ist noch größer: In einem breiten Kanal ist er breiter als ein Werkzeugradius. Der Arbeitsgang lehnt einen Vorwärtsschritt ab, dessen Rautiefen höher als 6.7 % des Werkzeugdurchmessers sind (0.67 mm bei einem 10-mm-Werkzeug), und nennt den längsten passenden Schritt. Ein Schritt von einem Werkzeugradius passt in einen schmalen Kanal; ein breiter Kanal braucht einen kürzeren Schritt, und in einem sehr breiten Kanal passt kein Vorwärtsschritt – die Ablehnung nennt ein größeres Werkzeug oder eine Tasche oder ein Adaptive. Die Standard-Eingriffsgrenze von 90 Grad kürzt einen längeren Schritt. Ein Hinweis nennt die Rautiefe, wenn sich eine Schlichtkontur lohnt.

**Häufige Ablehnungen:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (der Kanal ist zu schmal, als dass das Werkzeug darin Schleifen fahren kann; stellen Sie den Schnitt als einfache Nut her); "a loop width of ... leaves the channel" (die Schleifenbreite führt aus dem Kanal hinaus); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (der Vorwärtsschritt lässt Streifen stehen, die das Werkzeug nicht erreichen kann; das Gesetz für die Rautiefe gilt nur bis zum genannten Höchstschritt für dieses Werkzeug und diesen Kanal; in einem sehr breiten Kanal gilt kein Vorwärtsschritt, dann schneidet ein größeres Werkzeug, eine Tasche oder ein Adaptive); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (der Microlift würde den Rücklauf im Vorschub oberhalb der Sicherheitsebene fahren; verwenden Sie den Rücklauf mit Rückzug, um höher abzuheben).

<a id="slot-undercut"></a>

## Nut-Hinterschneidung

<!-- catalog:examples:start -->
**Beispielfälle**

Noch kein Katalogfall.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Schnittansicht des Fräsers, der außerhalb der Wand nach unten fährt, seitlich unter die Decke vorfährt und wieder herausfährt.](../../../operation-paths.svg#SlotUndercut)

**Für:** den Teil einer Nut, der unten breiter ist als an seiner Öffnung: eine T-Nut, eine Scheibenfedernut, einen Schwalbenschwanz, eine runde hinterschnittene Nut (Hinterschneidung). Der Kopf des Fräsers ist breiter als sein Hals, daher kann der Fräser nicht von oben in die Nut hinunterfahren. Er fährt außerhalb der Wand nach unten, fährt in der Tiefe mit Vorschub seitlich in die Nut, führt dort jeden Schnittdurchgang aus, fährt auf demselben Weg mit Vorschub wieder heraus und hebt erst dann ab.

**Werkzeug:** ein T-Nuten-, Scheibenfedernut-, Schwalbenschwanz- oder Lollipop-Fräser. In der Werkzeugbibliothek ist der Durchmesser der des Kopfes, die Span-Nutlänge ist die Höhe des Kopfes, und Durchmesser und Länge des Schafts sind die des Halses. Der Spitzenwinkel eines Schwalbenschwanzfräsers ist der Winkel zwischen seiner unteren Fläche und seiner Flanke (60 bei einem 60-Grad-Schwalbenschwanz). Die Span-Nutlänge eines Lollipop-Fräsers reicht bis dorthin, wo der Hals von der Kugel abgeht.

**Geometrie:** wird eingetippt. A und B sind die Enden der Mittellinie der Nut. Bulge (Wölbung) 0 ergibt eine gerade Nut; jeder andere Wert macht die Mittellinie zu einem Bogen von A nach B (der Tangens eines Viertels seines Winkels, positiv gegen den Uhrzeigersinn).

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Geometrie | A / B | (-20, 0) / (20, 0) |
| Geometrie | Bulge (Wölbung) | 0 (gerade) |
| Geometrie | Undercut width (Breite der Hinterschneidung) | 20 |
| Geometrie | Entry run-in (Anlauf zum Eintauchen) | 15 |
| Geometrie | Neck slot width (Breite der Nut für den Hals) | 0 (nichts über dem Hals) |
| Höhen | Bottom Z | die Bodenfläche der Hinterschneidung (die Spitze des Fräsers) |
| Durchgänge | Stepover (Zeilenabstand) | 3 |

Die Breite der Hinterschneidung wird an der breitesten Stelle des Fräsers gemessen: am Rand eines T-Nuten- oder Scheibenfedernutfräsers, an der Spitzenecke eines Schwalbenschwanzfräsers, am Äquator eines Lollipop-Fräsers. Der erste Durchgang läuft auf der Mittellinie. Jedes darauf folgende Paar von Durchgängen verbreitert die Hinterschneidung um die seitliche Zustellung.

**Der größte Arbeitseingriff.** Slot Undercut lehnt einen Arbeitseingriff ab, der zwischen zwei Durchgängen einen Streifen stehen lässt. Ein T-Nuten- oder Scheibenfedernutfräser räumt die ebene Fläche an seiner Bodenfläche: seinen Kopfdurchmesser abzüglich zweier Eckenradien, also erlaubt ein 10-mm-Fräser mit 1 mm Eckenradius höchstens 8 mm. Ein Schwalbenschwanzfräser räumt das schmale Ende seines Kopfes: Ein Schwalbenschwanzfräser mit 20 mm, 60 Grad und 5 mm hohem Kopf erlaubt höchstens 14.226 mm. Ein Lollipop-Fräser erlaubt höchstens seinen Kugeldurchmesser; die Kugel lässt Grate auf der Bodenfläche stehen, und ein Hinweis nennt sie, wenn sie hoch sind. Eine Nut, die zu schmal für einen Streifen ist, erlaubt jeden Arbeitseingriff.

Entry run-in (Anlauf zum Eintauchen) ist der Abstand von A, entlang der Linie der Nut zurück, bis zu dem Punkt, an dem der Fräser nach unten und wieder nach oben fährt. Legen Sie diesen Punkt außerhalb des Rohteils oder in eine Tasche, die ein früherer Arbeitsgang mit einem Schnitt hergestellt hat.

Stellen Sie zuerst mit einem Arbeitsgang Nut den Schnitt der Nut für den Hals her und geben Sie deren Breite als Neck slot width (Breite der Nut für den Hals) an. Ein Schwalbenschwanz oder eine Scheibenfedernut, die nach oben offen sind, brauchen keine Nut für den Hals.

**Prüfungen, die die Ausgabe durch den Postprozessor verhindern:** eine Z-Bewegung, während Material im Bereich des Fräserkopfs oder darüber steht ("moves the undercut cutter in Z with material in or over its head", bewegt den Fräser für die Hinterschneidung in Z, mit Material im oder über dem Kopf); der Hals oder der Werkzeughalter im Material oberhalb des Kopfes ("shank/ holder ... collides with the uncut stock", Schaft bzw. Werkzeughalter kollidiert mit dem noch nicht zerspanten Rohteil), was bei fehlender oder zu schmaler Nut für den Hals auftritt; der Kopf oder der Hals im Bauteil.

**Häufige Ablehnungen:** "entry slot ... mm is too narrow for the ... mm cutter neck" (die Nut zum Eintauchen ist zu schmal für den Hals des Fräsers); "undercut width ... mm is narrower than the ... mm cutter head" (die Breite der Hinterschneidung ist kleiner als der Fräserkopf); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (der Arbeitseingriff lässt Streifen stehen, die das Werkzeug nicht erreichen kann; höchstens der genannte Wert für dieses Werkzeug); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (Nut-Hinterschneidung führt den Schnitt mit einem T-Nuten-, Scheibenfedernut-, Schwalbenschwanz- oder Lollipop-Fräser aus).

**Simulation:** Die Ansicht des Rohteils trägt die tatsächliche Form von Kopf und Hals ab, sodass die Hinterschneidung unter ihrer Decke sichtbar wird. Die Programmprüfung, die vor der Ausgabe durch den Postprozessor läuft, liest das Rohteil von oben und lässt das Rohteil einer Hinterschneidung so, wie es war; stattdessen beurteilen die oben genannten Prüfungen die Hinterschneidung.

## Trace

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Ansicht von oben auf eine Werkzeugbahn auf der Mittellinie, die einer gewählten Kette folgt.](../../../operation-paths.svg#Trace)

**Für:** das Führen der Werkzeugmitte exakt entlang gewählter Kanten in einer Tiefe: Nuten, angerissene Linien, Schneiden entlang einer Kette. Es wird kein Werkzeugversatz angewendet, daher kann jeder Fräser oder ein Kegelwerkzeug verwendet werden.

**Auswahl:** Kantenketten, offen oder geschlossen. **Einstellungen:** Top Z, Bottom Z und Stepdown (Schnitttiefe) 5 unter Heights, Vorschübe unter Feeds. Es gibt keine Registerkarte Passes. **Häufige Ablehnung:** "empty trace region" (leerer Trace-Bereich), wenn nichts Verwendbares gewählt ist.

Um das Rohteil ohne ein 3D-Bauteil zu markieren, legen Sie eine Skizze auf das Rohteil und wählen Sie das Profil, einzelne Ketten oder einen Layer. Trace und Gravieren folgen offenen und geschlossenen Ketten und behalten Kreisbögen bei. Das Werkzeug hebt zwischen getrennten Strichen ab. Die Verifikation prüft die Markierung gegen das Rohteil und kann die Ausgabe durch den Postprozessor blockieren, wenn der Schnitt unsicher ist.

**Do not touch** unter **Geometry > Boundary > Boundaries** schützt Modellflächen oder Kantenketten. Wählen Sie **Pick protected**, schließen Sie die Auswahl ab und wählen Sie **Apply**. Trace teilt die Schnittfahrten um geschützte Elemente herum auf und prüft das Eintauchen, das Abheben und die Verbindungen im Eilgang gegen die vollständige Werkzeugbaugruppe. **Clearance** fügt einen zusätzlichen Sicherheitsabstand hinzu; ein vollständig blockierter Schnitt wird abgelehnt, und die Meldung nennt das Element. Die Ablehnung nennt jedes geschützte Element, auf das das Werkzeug trifft, nicht nur das erste, sodass Sie alle in einem Durchgang beheben können. Nehmen Sie nicht dasselbe Element sowohl in die Auswahl zur Bearbeitung als auch in die geschützte Auswahl auf.

Trace nimmt einen **Start point** und einen **Exit point** an, eingetippt in Modell-X und -Y (dieselben Zeilen wie bei 2D Contour) oder über MCP `edit_operation` gesetzt. Die Schleife, die dem Startpunkt am nächsten liegt, wird zuerst abgefahren, ab der Stelle, an der der Punkt auf sie trifft; die Schleife, die dem Punkt für den Werkzeugaustritt am nächsten liegt, wird zuletzt abgefahren und endet dort, wo dieser Punkt auf sie trifft. Eine Auswahl ändert nur die Anfangspunkte geschlossener Schleifen und die Reihenfolge der Schleifen, sodass der Schnitt derselbe ist wie ohne Auswahl. Eine Auswahl wird mit einer Meldung abgelehnt, die sie nennt, wenn sie außer Reichweite liegt (mehr als 1.5 Werkzeugdurchmesser von einer Schleife entfernt), wenn sie von zwei Stellen gleich weit entfernt ist, wenn eine einzelne geschlossene Schleife nicht sowohl den Start als auch den Werkzeugaustritt aufnehmen kann, sowie bei einem geschwenkten Trace oder einem aus einer Skizze gewählten Trace.

## Gravieren

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Ansicht von oben auf eine Werkzeugbahn zum Gravieren, die der Mittellinie der Markierung folgt.](../../../operation-paths.svg#Engrave)

**Für:** dieselbe Fahrt auf der Mittellinie wie bei Trace, benannt nach dem Gravieren von Text und Markierungen mit einem V-Fräser. Wählen Sie Gravieren, wenn es um das Markieren geht, und Trace, wenn es eine funktionale Nut ist; die Werkzeugbahn ist dieselbe.

**Auswahl und Einstellungen:** wie bei Trace.

**Do not touch** unter **Geometry > Boundary > Boundaries** gilt auch für Gravieren. Wählen Sie geschützte Modellflächen oder Kantenketten und stellen Sie **Clearance** (Sicherheitsabstand) wie bei Trace ein. Die Werkzeugbahn lässt um sie herum Lücken und hält die Schneiden, den Schaft und den Werkzeughalter frei, auch beim Eintauchen, beim Abheben und bei Verbindungen im Eilgang. Ein Schnitt, für den kein sicherer Platz vorhanden ist, wird abgelehnt. Wählen Sie **Apply**, um die Auswahl zu übernehmen.

Gravieren übernimmt **Start point** und **Exit point** von Trace, mit derselben Reichweite von 1.5 Werkzeugdurchmessern und denselben Ablehnungen: Der Schnitt beginnt mit der Schleife, die dem Startpunkt am nächsten liegt, ab der Stelle, an der der Punkt auf sie trifft, und die Schleife, die dem Punkt für den Werkzeugaustritt am nächsten liegt, wird zuletzt geschnitten. Eine Auswahl zusammen mit Elementen unter **Do not touch**, bei einem Gravieren aus Skizzenstrichen oder bei einem geschwenkten (3+2) Gravieren wird mit einer Meldung abgelehnt, die sie nennt, und nicht stillschweigend verworfen. Ohne Auswahl bleibt die Werkzeugbahn unverändert.

<a id="typed-text"></a>

### Eingetippter Text

Um eine Teilenummer oder eine Beschriftung zu gravieren, tippen Sie sie auf der Seite Engrave ein. Wählen Sie in der Liste **Source** den Eintrag **New text…**. Unter der Zeile Source öffnet sich ein Formular: der Text, die Versalhöhe, der Buchstabenabstand, X und Y auf dem Rohteil und der Winkel. **Pick on stock** füllt X und Y aus einem Punkt auf der Oberseite des Rohteils. **Engrave this text** platziert den Text als Profil auf der Oberseite des Rohteils und macht ihn zur Source dieses Arbeitsgangs, in einem einzigen Rückgängig-Schritt.

Das Formular lehnt dieselben Eingaben ab wie die Seite Stock und nennt jede einzelne: einen leeren Text, ein Zeichen ohne Glyphe (auch Kleinbuchstaben), eine Höhe oder einen Abstand außerhalb der Grenzen oder ein fehlendes Rohteil. Ein abgelehnter Text bleibt im Formular, damit Sie ihn korrigieren können.

Ist ein eingegebener Text die Source, ändert **Update text** dieses Profil in einem einzigen Rückgängig-Schritt. Eine neue Position verschiebt das Profil; ein neuer Text, eine neue Höhe oder ein neuer Abstand erzeugt das Profil unter demselben Namen neu. Das Profil ist ein normales Rohteilprofil: Es ist unter **Stock → Profiles** aufgeführt, und auch ein anderer Arbeitsgang kann es verwenden. Eine Aktualisierung ändert es für jeden Arbeitsgang, der es verwendet, und diese müssen neu erzeugt werden. **Close text** schließt das Formular; **Edit text** öffnet es wieder. Das Formular kennt die Werte eines Textes, der in dieser Sitzung erstellt wurde; wählen Sie nach erneutem Öffnen eines Projekts **New text…**, um einen neuen zu erstellen.

## V-Carve

<!-- catalog:examples:start -->
**Beispielfälle**

Noch kein Katalogfall.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Ansicht von oben: Die Spitze des V-Fräsers folgt der Mittellinie eines ausgewählten Umrisses.](../../../operation-paths.svg#VCarve)

**Zweck:** Buchstaben, Logos und andere geschlossene Formen mit dem Kegel eines V-Fräsers einarbeiten. Die Spitze folgt der Mittellinie jedes ausgewählten Umrisses und taucht so tief ein, wie die Form an dieser Stelle breit ist, sodass der Kegel beide Wände gleichzeitig berührt. Wählen Sie diesen Arbeitsgang statt Gravieren, wenn die Form eine Breite hat und nicht nur ein Strich ist.

Die Mittellinie ist die **Mittelachse**: die Mittelpunkte der Kreise, die in den Umriss passen und seine Wände berühren. Ihr jeweiliger Radius und der eingeschlossene Winkel des V-Fräsers bestimmen die Tiefe der Spitze unter Top Z. Zum Beispiel benötigt ein 90-degree V-Fräser in einem geraden, 2 mm breiten Strich etwa 1 mm Tiefe (die Werkzeugbahn lässt ein kleines Aufmaß an der Wand); ein schmalerer Strich steigt zur Oberfläche hin an. **Bottom Z** auf **Heights** begrenzt diese Tiefe. Liegt Bottom Z nur 0.5 mm unter Top Z, behält dieser Strich eine nicht ausgeräumte Bodenfläche, sofern nicht **Flat clearing** auf **Passes** aktiviert ist. Wählen Sie geschlossene Umrisse und einen V-Fräser; die unten genannten Ablehnungen wegen des Werkzeugs und fehlender Höhen nennen, was korrigiert werden muss.

**Werkzeug:** ein Fasenfräser (V-Fräser). Sein Spitzenwinkel bestimmt den Kegel, und seine Schneidenlänge muss den tiefsten Schnitt abdecken.

**Auswahl:** geschlossene Umrisse. Der V-Fräser führt den Schnitt innerhalb davon aus.

Mit einem ganzen Modell als Quelle führt der V-Fräser den Schnitt innerhalb des Umrisses aus, den das Modell bei Top Z hat. Verwenden Sie dafür ein Modell, das nur aus den Buchstaben besteht, wobei jedes Loch eines Buchstabens (wie in einem O) zur Unterseite des Modells hin offen ist. Ein Bauteil, in das die Buchstaben eingraviert sind oder das neben dem Umriss eine tiefere ebene Fläche hat, wird abgelehnt: Die Gravur würde einen Schnitt in seine fertige Oberseite setzen. Wählen Sie stattdessen die Kanten der Gravur.

Mit dem Rohteil als Quelle führt der V-Fräser den Schnitt innerhalb des Umrisses des Rohteils aus. Ein Rohteil, das ein solches Bauteil enthält, wird ebenfalls abgelehnt, wenn die Gravur tief genug geht, um das Bauteil zu erreichen. Dasselbe gilt für ein Bauteil mit einer schrägen oder einer runden Fläche über Bottom. Die Meldung nennt das Bauteil. Um nur das Rohteil über dem Bauteil zu gravieren, setzen Sie Bottom über das Bauteil.

Eine Auswahl auf dem Rohteil, zum Beispiel seine Oberseite, folgt derselben Regel, wenn die gewählte Fläche die Oberseite eines solchen Bauteils überdeckt, auch die eines gewählten Bauteils neben dem Rohteil. Die Kanten der Gravur und der Grund um erhabene Buchstaben werden graviert. Setzen Sie Bottom auf die Bodenfläche der Gravur oder auf den Grund: Ein tieferes Bottom wird abgelehnt. Der V-Fräser muss auch den Wänden der Gravur folgen. Wenn eine Wand flacher als die Flanke des V-Fräsers ist oder wenn eine steile Fläche in der gewählten Vertiefung steht, wird V-Carve abgelehnt, und die Meldung gibt die Tiefe des Schnitts an. Ein V-Fräser mit einem größeren Winkel kann einer flacheren Wand folgen. Wo sich zwei Wände an einer Ecke des Bauteils treffen, die in die Gravur hineinragt, müssen sie steiler als die Flanke sein. Setzen Sie Top auf die Höhe des Bauteils neben dem gewählten Umriss: Wenn das Bauteil dort höher als Top ist, schneidet die Flanke des V-Fräsers es, und V-Carve wird abgelehnt.

Das Netz des Modells oder eines Bauteils im Rohteil muss zeigen, welche seiner Seiten außen ist. Ein Volumenkörper mit Facetten in beiden Umlaufrichtungen oder mit einer offenen Hülle wird abgelehnt, weil eine Gravur darin übersehen werden kann. Eine Lücke im Netz, die breiter als 0.005 mm ist, ergibt eine offene Hülle. Ein Modell mit einem geschlossenen Hohlraum über Bottom wird ebenfalls abgelehnt. Reparieren Sie das Netz oder exportieren Sie das Modell erneut, oder wählen Sie die Kanten der Gravur. Dasselbe gilt für eine Auswahl auf dem Rohteil, die die obere Fläche eines solchen Bauteils überdeckt.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Top Z | die Oberseite des Modells (die Starttiefe) |
| Höhen | Bottom Z | 2 unter Top Z (die maximale Tiefe der Spitze) |
| Höhen | Stepdown (Schnitttiefe) | 5 |
| Durchgänge | Flat clearing (ebenes Ausräumen) | aus |
| Durchgänge | Floor stepover (Seitliche Zustellung auf der Bodenfläche) | 0.25 (nur bei eingeschaltetem ebenem Ausräumen angezeigt) |

Wo die Form bei maximaler Tiefe breiter als der Kegel ist, hält die Spitze bei Bottom Z an. Das ebene Ausräumen führt dann einen ebenen Schnitt dieser Bodenfläche mit der zugehörigen seitlichen Zustellung aus; ist es ausgeschaltet, bleibt an den breiten Stellen das Material stehen, das der Kegel nicht erreicht.

**Der größte Arbeitseingriff auf der Bodenfläche.** Das Räumen der ebenen Fläche lehnt einen Bodeneingriff ab, der eine Rippe in voller Tiefe stehen lassen kann. Die Grenze ist die halbe Breite des Schnitts, den der Kegel bei der maximalen Tiefe ausführt: Ein 90-Grad-V-Fräser in 2 mm Tiefe erlaubt höchstens 1.990 mm. Die scharfe Spitze lässt bei jedem Arbeitseingriff kleine Grate stehen; ein Hinweis nennt sie, wenn sie hoch sind.

**Häufige Ablehnungen:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve führt den Schnitt mit dem Kegel eines V-Fräsers aus und braucht einen Fasenfräser); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (die Spannut des Kegels ist kürzer als die maximale Tiefe dieses V-Carve); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (der Arbeitseingriff auf der Bodenfläche lässt Streifen stehen, die das Werkzeug nicht erreichen kann); "V-Carve needs Top of Part Z: set the height" (V-Carve braucht Top of Part Z; setzen Sie die Höhe); "this model has a flat floor ... mm under Top beside that outline" (das Modell hat neben diesem Umriss eine ebene Bodenfläche unter Top); "this model closes a hole of that outline under Top" (das Modell schließt ein Loch dieses Umrisses unter Top); "the model has a body with facets that are wound both ways", "with an open shell", "with an edge that more than two facets share", "with no volume" oder "that is wound inside-out" (das Modell hat einen Volumenkörper mit Facetten in beiden Umlaufrichtungen, mit offener Hülle, mit einer Kante, die mehr als zwei Facetten teilen, ohne Volumen oder mit nach innen gerichtetem Umlaufsinn) (auch ein geschlossener Hohlraum über Bottom of Part Z: setzen Sie Bottom darüber); "the picked recess has a steep finished face that the V-bit cannot follow" (die gewählte Vertiefung hat eine steile fertige Fläche, der der V-Fräser nicht folgen kann); "this part stands over Top of Part Z beside the picked area" (das Bauteil ragt neben der gewählten Fläche über Top of Part Z hinaus).

<a id="2d-chamfer"></a>

## 2D-Anfasen

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Schnittansicht: Der Kegel des Werkzeugs zum Anfasen liegt an der Fasenfläche an.](../../../operation-paths.svg#Chamfer2D)

**Zweck:** eine Oberkante mit einem Fasenfräser in einem Durchgang brechen: Der Kegel des Werkzeugs liegt auf der Fasenfläche. Wählen Sie diesen Arbeitsgang statt Entgraten für eine Fase mit festgelegter Breite an 2D-Kanten.

**Auswahl:** die Kanten oder die Flächen, deren Oberkante die Fase erhält. Erfordert ein Werkzeug mit Kegel (Fasenwerkzeug), dessen Kegel zum Winkel passt.

Ein aufrechtes 2D-Anfasen an geschlossenen Schleifen mit einem Spitzenversatz von null akzeptiert einen **Start point** und einen **Exit point**, auf der Seite des Arbeitsgangs und über MCP. Jede Schleife erhält weiterhin einen Schnitt über den vollen Umlauf in ihrer eigenen Richtung, wobei an der ausgewählten Nahtstelle ein- und ausgefahren wird. Liegen die beiden ausgewählten Punkte auf verschiedenen Schleifen, wird die Startschleife zuerst und die Schleife mit dem Werkzeugaustritt zuletzt geschnitten. Zwei getrennte Ansatzstellen auf einer Schleife, offene oder gemischte Fahrten, Eingaben aus einer Skizze, ein geneigtes Werkzeug und ein Spitzenversatz werden abgelehnt, und die Meldung nennt sie beim Namen.

Bei einer aufrechten Aufspannung mit Rohteil können ein platziertes DXF-Profil oder ausgewählte geschlossene Ketten einer Skizze den Arbeitsgang ohne Bauteilmodell steuern. **Auto** liest die Verschachtelung innerhalb jedes Profils: Äußere Schleifen sind Zapfenkanten und Löcher sind Bohrungskanten. **Inside** und **Outside** verwenden die angegebene Materialseite. Jede ausgewählte Kette muss geschlossen sein und auf dem Raster von 0.000001 mm einen nicht leeren Bereich behalten. Bei einer offenen oder im Raster zusammengefallenen Kette wird die gesamte Auswahl abgelehnt und die Kette beim Namen genannt, statt dass sie neben einer anderen Kette stillschweigend verschwindet.

Eine Skizze erlaubt keinen Schnitt in ein Bauteil, das erhalten bleiben soll. Die bestehenden Prüfungen für Kegel, Reichweite, Spitzenversatz, Sicherheitsabstand und Postprozessor gelten. Kreisförmige Ketten einer Skizze verwenden eine toleranzbegrenzte Bogenanpassung in XY und können vom Postprozessor als G2/G3 ausgegeben werden; gerade Seiten bleiben linear. Vor dem Erzeugen einer Werkzeugbahn wird jedes ausgewählte Paar bei allen Spitzenversätzen und Materialseiten geprüft. Zusammenfallende Ketten, widersprüchliche abgetastete Begrenzungen und ineinanderliegende Ketten mit gemeinsamer Kante werden abgelehnt, und die Meldung nennt beide Namen. Die Wahl einer anderen Seite umgeht die Prüfung nicht.

Die Prüfung verwendet die abgetasteten, auf das Raster gerundeten Umrisse, nicht die exakten Beziehungen zwischen den ursprünglichen Kurven. Eine zusammenhängende Begrenzung, die irgendwo echt außerhalb eines anderen Bereichs und an anderer Stelle um mehr als die Paartoleranz innerhalb davon liegt, wird abgelehnt, auch wenn die boolesche Bereinigung ihre dünne abgeschnittene Fläche verliert. Die bestehenden Prüfungen der Schnittpunkttiefe und des Eindringens nach innen gelten ebenfalls. Eine ungültige oder überlaufende geprüfte Rasterarithmetik wird mit Nennung des Namens abgelehnt.

Die Paartoleranz addiert die tatsächlichen Sehnenfehler beider Ketten, Rechenzuschläge für die Platzierung und 0.000016 mm für Rastereffekte. Der angeforderte Sehnenfehler beträgt 0.0001 bis 0.0005 mm, aber die Obergrenze von 1,024 (eintausendvierundzwanzig) Schritten kann den tatsächlichen Fehler eines großen Bogens vergrößern. Bei Toleranz 0.01 haben gleiche R4-Kreise eine Paartoleranz von etwa 0.001012884 mm; gleiche R200-Kreise etwa 0.001898476 mm. Manche Überkreuzungen unterhalb der Paartoleranz werden weiterhin akzeptiert; nicht jede Überlappung wird gefunden.

Berührungen und echte Verschachtelung werden nicht in jedem Fall akzeptiert. Insbesondere:

- R4-Kreise, die sich um 0.0001 mm überlappen, können getrennte Abtastpunkte haben und vom Postprozessor ausgegeben werden.
- Eine Form, die innerhalb einer anderen gezeichnet ist und sie berührt oder einen winzigen Spalt zu ihr hat, kann abgelehnt werden, wenn das Abtasten eines beliebigen unterstützten Kurventyps in gerade Segmente dazu führt, dass sich die Umrisse schon vor dem Runden auf das Raster kreuzen. Bei Toleranz 0.01 mm haben R4 bei `(0,0)` und R2 bei `(1.19994,1.59992)` einen gezeichneten Spalt von 0.0001 mm, dennoch kreuzen sich ihre abgetasteten Umrisse und werden abgelehnt. Es wird weder ein größter Spalt zugesagt noch garantiert, dass jeder größere Spalt funktioniert; große Kurven an der Obergrenze von 1,024 (eintausendvierundzwanzig) Schritten können größere Abtastfehler haben.
- Winzige tatsächliche Berührungen gerader Kanten können beim Runden zu zusammenfallenden Begrenzungen auf dem Raster werden und abgelehnt werden.
- Eine geradseitige Form kann **wie gezeichnet** eine andere von innen berühren oder einen positiven Spalt haben, der kleiner als das Raster ist, und dann beim Runden teilweise nach außen geraten. Reicht derselbe zusammenhängende Umriss an anderer Stelle um mehr als die Paartoleranz nach innen, wird er abgelehnt. Ein kleiner gezeichneter Spalt kann verloren gehen; es wird weder ein exakter größter verlorener Spalt angegeben noch eine Garantie für jede Berührung oder verschachtelte Form. Dies betrifft das Runden auf das Raster, getrennt von der Kurvenabtastung. Berührungen ausschließlich von außen und eine abgetastete Form, die nach dem Runden innen bleibt, werden durch diese Rundungsgrenze nicht neu abgelehnt.

Die Rasterkontrollfälle mit gerader Wand, innen bleibender schräger Kante, getrennten und verschachtelten Formen können erzeugt und vom Postprozessor ausgegeben werden. Die Kontrollfälle mit Bogen und schräger Wand werden auch bei der Standard-Verbindungstoleranz und bei 0.00001 mm vom Postprozessor ausgegeben. Ein Kontrollfall mit einem Kreis, der innen eine Achse berührt, wird erzeugt, aber der bestehende Befund "cross in XY at shared depth" (Kreuzung in XY auf gemeinsamer Tiefe) blockiert seine Ausgabe durch den Postprozessor. Eine innenliegende Schräge abseits des Rasters und eine innere Kreisberührung in einer nicht abgetasteten Richtung werden abgelehnt. Dies sind bestimmte Kontrollfälle, keine Zusage für jede Zeichnung, auf die dieselbe allgemeine Beschreibung zutrifft. Prüfen Sie die Ablehnung mit Namensnennung und die erzeugten Bewegungen; das Erzeugen allein garantiert nicht, dass die Ausgabe durch den Postprozessor erlaubt ist.

Bei einem Spitzenversatz ungleich null wird eine versetzte Fahrt, die eine benachbarte ausgewählte Fahrt überlappt, ebenfalls abgelehnt, und die Meldung nennt die Kette beim Namen; die bestehende Prüfung des Sicherheitsabstands wird durch die Abtasttoleranz nicht gelockert. Die bestehende Prüfung der Versatzbänder hat ebenfalls eine Rastergrenze: Eine Überlappung oder ein Spalt der Bänder unterhalb des Rasters kann beim Runden verschwinden. Bei Wänden bei X=0 und X=2 und einem minimalen Kegelradius von 1.0000002 mm liegt eine ideale Bandüberlappung von 0.0000004 mm unterhalb dieses Rasters. Die neue Auswahlprüfung ändert diese bestehende Grenze nicht. Belassen Sie die Einstellungen unter **Boundary** auf ihren Standardwerten: Der Kegel beim Anfasen liegt an der ausgewählten Wand an, daher kann seine Fahrt weder versetzt noch beschnitten werden. Diese bestehende Ablehnung gilt für Quellen aus Modell und Skizze gleichermaßen; wählen Sie stattdessen andere Ketten.

Geben Sie über MCP das Profil als Quelle von `add_operation` an, oder verwenden Sie `list_features` und `set_operation_geometry`, um seine Ketten- oder Layer-IDs auszuwählen. Seite und Richtung bleiben Parameter des Arbeitsgangs. Erzeugen und verifizieren Sie die Werkzeugbahn, bevor Sie den Postprozessor ausführen. Speichern und erneutes Öffnen erhalten die ausgewählten Ketten und die Werkzeugbahn. Der neue, nur für das Anfasen aus einer Skizze geltende Bestandteil des Stempels macht Werkzeugbahnen, die mit früheren PR-Builds gespeichert wurden, veraltet, sodass eine alte überlappende Werkzeugbahn nicht allein deshalb vom Postprozessor ausgegeben werden kann, weil ihre Eingaben unverändert sind. Erzeugen Sie sie unter den neuen Auswahlprüfungen neu. Das Anfasen aus einer Skizze erfasst außerdem die exakte Primitivgeometrie jeder verwendeten Zeichnung einmal in einem Fingerabdruck. Wird eine Zeichnung unter demselben Namen ersetzt, kann die alte Werkzeugbahn nicht mehr allein deshalb aktuell bleiben, weil ihre Ketten-IDs unverändert sind. Auch das Bearbeiten eines anderen Teils derselben Zeichnung kann den Arbeitsgang veralten lassen; erzeugen Sie ihn neu. Die für die Auswahl verwendeten Ketten-IDs bleiben stabil. Die Stempel für das Anfasen am Modell, das Entgraten und andere Arbeitsgänge sind unverändert.

Um nur einen Teil der Kantenschleife eines Volumenkörper-Modells anzufasen, wählen Sie eine oder mehrere offene Ketten. Verbundene Auswahlen ergeben einen Lauf. Getrennte Ketten erhalten getrennte Läufe. Der Fräser fährt in jeden Lauf auf der Leerschnittseite ein und aus. Jeder Lauf braucht eine Modellwand in der Fasentiefe. Wenn **Top of Part Z** über der gewählten Kante liegt und darunter in der Fasentiefe keine Wand gefunden wird, liest der Lauf stattdessen die Wand knapp unter der gewählten Kante, und der Kegel arbeitet von der eigenen Höhe der Kante aus. Ein Lauf, der an keiner der beiden Stellen eine Wand hat, wird abgelehnt: "the selected open chamfer edge has no model wall at the programmed chamfer depth". Lassen Sie bei offenen Ketten die **Boundary**-Einstellungen, die den Bereich durch eine Begrenzung formen, ausgeschaltet.

**Do not touch** auf der Registerkarte Geometry schützt Modellflächen oder Kantenketten vor einer Fasenbearbeitung mit 2D Chamfer. Wählen Sie **Pick protected**, wählen Sie die Elemente aus und dann **Apply**. **Clearance** vergrößert den Abstand. Die übrigen Boundary-Einstellungen zur Begrenzung gelten weiterhin nicht. Die Bahn des Kegels ist die gewählte Kante, daher wird sie um ein Element herum weder verschoben noch gekürzt. Jeder Schnitt, jedes Eintauchen und jede Verbindung wird gegen das gesamte Werkzeug geprüft: den Kegel, die Spannuten darüber, den Schaft und den Werkzeughalter. Der Kegel wird als Kegel gerechnet, nicht als der ihn umgebende Zylinder. Verbindungen im Eilgang führen bei aufrechter Aufspannung über ein geschütztes Element hinweg. Eine Bahn, die trotzdem näher als der Sicherheitsabstand herankommt, wird abgelehnt; die Meldung nennt das Element (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`), und der Postprozessor gibt nichts aus. Wählen Sie offene Ketten, um nur an den Kanten eine Fase zu erzeugen, die Abstand halten. Eine Fläche der angefasten Kante selbst kann nicht geschützt werden: Der Kegel schneidet sie, und die Ablehnungsmeldung nennt sie.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Geometrie | Chamfer width (Fasenbreite) | 0.8 |
| Geometrie | Chamfer angle (Fasenwinkel) | 45° |
| Geometrie | Side (Seite) | Auto |
| Geometrie | Tolerance (Toleranz) | 0.01 |

Die Bodenfläche wird nicht eingestellt: Sie ergibt sich aus Breite und Winkel. Eine Registerkarte Passes gibt es nicht.

**Häufige Ablehnungen:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (die Fasenbearbeitung führt ihre Fläche auf einem Kegel und braucht einen Fasenfräser); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (die Fase braucht einen Kegel mit passendem Winkel; das genannte Werkzeug hat einen anderen); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (die Schneidenlänge am Kegel ist kürzer als die Tiefe, in der diese Fläche liegt).

Bei einem geschlossenen Durchgang aus einer Modellquelle schreibt die Fasenbearbeitung 2D Chamfer Bögen mit Kreisinterpolation (G2/G3), wo die Anpassung innerhalb der Toleranz bleibt.

## Circular

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Ansicht von oben auf konzentrische Durchgänge, die eine kreisförmige Tasche ausräumen.](../../../operation-paths.svg#Circular)

**Für:** eine runde Tasche mit vorgegebenem Mittelpunkt und Radius, mit Schnitten in Ringen, mit ebener oder gewölbter Bodenfläche (**Vault - dome floor**). Wählen Sie diese Bearbeitung statt Pocket, wenn der Kreis eine Bemaßung ist und keine Modellfläche.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Geometrie | Center X / Center Y (Mittelpunkt X / Mittelpunkt Y) | 0 / 0 |
| Geometrie | Radius | 25 |
| Geometrie | Vault - gewölbte Bodenfläche | aus |
| Durchgänge | Stepover / Stock to leave (Seitliche Zustellung / Aufmaß) | 3 / 0 |
| Höhen | Stepdown (Schnitttiefe) | 5 |
| Anfahrweg / Abfahrweg | Entry (Eintauchen) | Plunge (Eintauchen), Helixradius 1 |

Circular mit ebenem Boden schneidet alle Ringe einer Tiefenstufe in einem Zug auf Tiefe, mit einem Eintauchen je Tiefenstufe am ersten Ring der Reihenfolge **Pass starts at**. Die Verbindung von einem Ring zum nächsten ist ein radialer Vorschub in der Schnittebene, nach dem Ringgesetz nachweislich frei, sodass das Werkzeug nicht an jedem Ring hochfährt und neu eintaucht. Eine Verbindung, deren Freiheit sich nicht nachweisen lässt, hebt stattdessen ab, und ein Hinweis an der Werkzeugbahn nennt den Grund. Die Ringradien und die Bögen jedes Rings ändern sich nicht.

Ein ebenes Circular nimmt einen Startpunkt und einen Austrittspunkt an (die Registerkarte Geometry oder ein Klick in das Ansichtsfenster). Jeder Punkt wird als Strahl von der Mitte des Kreises aus gelesen; nur sein X und Y zählen. Der erste Ring in der Reihenfolge von **Pass starts at** beginnt auf dem Startstrahl, und jeder folgende Ring beginnt auf dem gegenüberliegenden Strahl. Auf der letzten Ebene schneidet der letzte Ring eine volle Umdrehung und läuft dann in Schnittrichtung weiter bis zum Austrittsstrahl. Ein Punkt in der Mitte, außerhalb des Kreises, auf einem gewölbten Circular oder auf einem geschwenkten Circular wird abgelehnt, und die Meldung nennt ihn beim Namen. Ist kein Punkt gesetzt, ändert sich die Werkzeugbahn nicht.

Mit einem Abfahrweg **Perpendicular** verlässt der letzte Ring jeder Tiefenstufe die Wand im Schnittvorschub, gerade zur Kreismitte hin, bevor das Werkzeug abhebt. Ein Ring, der für den Abfahrweg zu klein ist, hat keinen Platz, um seitlich wegzufahren: Dort fährt das Werkzeug im Vorschub senkrecht nach oben aus seinem eigenen Schnitt, und die Werkzeugbahn weist darauf hin. Ist kein Abfahrweg eingestellt, ändert sich die Werkzeugbahn nicht.

Eine abgehobene Verbindung kommt über die von Ihnen gewählte Rampe oder Helix wieder nach unten. Wo das nicht möglich ist, führt das Werkzeug stattdessen ein Eintauchen aus. Führt dieses Eintauchen in eine Säule, die kein früherer Schnitt ausgeräumt hat, warnt die Werkzeugbahn mit `EntryStandIn` (und zählt jedes solche Eintauchen), und der Hinweis lautet "plunged into material at the plunge feed" (mit Eintauchvorschub in den Werkstoff eingetaucht). Die Warnung ist nur ein Hinweis: Die Ausgabe über den Postprozessor wird nicht zurückgehalten. Ein Werkzeug, das nicht über die Mitte schneidet, erhält dieses Eintauchen nie; seine abgehobenen Verbindungen kommen über eine Helix wieder nach unten. Ein Mittelpunkt, der um den Bruchteil eines Mikrometers neben dem Mikrometerraster liegt, verbindet seine Ringe wie jeder andere in der Ebene.

Eine **Vault**-Bodenfläche behält die Reihenfolge Ring für Ring bei: Jeder Ring hat seine eigene Tiefenstaffelung, und Circular fährt senkrecht zur **Clearance**-Ebene hoch, die unter **Heights** eingestellt ist, quert dort und taucht in den nächsten Ring ein. Zum Beispiel quert bei Top Z 0 und Clearance Z 10 mm die Überfahrt zwischen den Vault-Ringen bei Z 10, auch wenn die Ringe unterhalb von Z 0 schneiden. Eine "clearance plane below the first cut level" (Ebene der Sicherheitshöhe unter der ersten Schnittebene) wird abgelehnt; erhöhen Sie vor dem Generieren die Sicherheitshöhe (Clearance).

**Häufige Ablehnungen:** "circle radius must be positive" (der Kreisradius muss positiv sein); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (die seitliche Zustellung muss innerhalb des Fräserradius bleiben; der letzte Ring könnte einen unzerspanten Kern stehen lassen).

## Gewinde

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Ansicht des schraubenförmigen Werkzeugwegs um ein Innengewinde.](../../../operation-paths.svg#Thread)

**Für:** das Fräsen eines Innengewindes mit einem schraubenförmigen Gewindefräser. Wählen Sie dieses Verfahren statt eines Bearbeitungszyklus mit Gewindebohrer bei großen Gewinden, harten Werkstoffen oder einer Maschine ohne Arbeitsspindel für starres Gewindebohren. Die Gewindesteigung kommt vom Werkzeug.

**Auswahl:** Bohrungen, gefunden mit **Detect holes**. Werkzeug: ein Gewindefräser (ein Werkzeug vom Typ Gewindebohrer, das die Gewindesteigung enthält).

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Bottom Z | eigene Bodenfläche jeder Bohrung (Überschreiben optional) |
| Durchgänge | Radiale Zustellung pro Durchgang | 0.1 |
| Feeds (Vorschübe) | Climb milling (Gleichlauffräsen) | ein (ein Rechtsgewinde) |

**Ein Gewinde unter einer Zylindersenkung** wird von der Bodenfläche der Senkung abwärts in der engeren Bohrung darunter geschnitten. Drei Fälle werden abgelehnt, und die Meldung nennt den Fall mit X Y der Bohrung: eine Bohrung, die nicht ununterbrochen bis zur Bodenfläche des Gewindes hinabreicht ("thread milling cuts only a bore it can see"); ein Gewinde, das in die Stufe hineinreicht, wobei die enge Bohrung über der Bodenfläche des Gewindes weniger als eine Gewindesteigung tief ist; und eine Stufe, die innerhalb des Außendurchmessers des Gewindes steht, wo die Zähne des Fräsers in sie schneiden würden.

**Ein Durchgangsloch** erhält bis zu seinem Austritt ein Gewinde. Der Fräser fährt um den **Break-through** (Registerkarte Heights) über den Austritt hinaus. Der Standard ist eine Teilung, oder ein Viertel der Steigung bei einem Gewinde mit mehr als 4 Gängen, weil der Bogen des Anfahrwegs ein Viertel der Steigung ansteigt, bevor das Gewinde beginnt. Wenn Sie einen kürzeren Überstand als diesen Anstieg angeben, hat der Arbeitsgang einen Hinweis, der sagt, wie viel der Bohrung an ihrem Austritt kein Gewinde hat. Der Fräser braucht so viel freien Platz unter dem Bauteil.

**Häufige Ablehnungen:** "thread milling needs at least one hole" (das Gewindefräsen braucht mindestens eine Bohrung); "a thread mill needs a positive pitch to time its helix against" (ein Gewindefräser braucht eine positive Gewindesteigung, auf die er seine Helix abstimmt); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (die Zustellung muss zwischen null und der Gewindetiefe dieser Steigung liegen); "the thread at (...) reaches into the step ..." (das Gewinde an dieser Stelle reicht in die Stufe); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (die Stufe über dem Gewinde steht innerhalb seines Außendurchmessers).

## Bohren

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Seitenansicht eines axialen Bohrhubs und Rückzugs.](../../../operation-paths.svg#Drill)

**Für:** Bohren, Anbohren, Gewindebohren und Ausbohren im Zyklus mit festen Bearbeitungszyklen. **Detect holes** füllt die Bohrungsliste aus dem Modell; ein neuer Bohrer-Arbeitsgang ist zunächst leer und verweigert das Generieren, bis er Bohrungen enthält.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | R plane (feed starts here) (R-Ebene, hier beginnt der Vorschub) (`top_z` in MCP) | Modelloberseite + 2 mm |
| Höhen | Bottom Z | eigene Bodenfläche jeder Bohrung; **Override the hole floors**, um eine festzulegen |
| Durchgänge | Cycle (Bearbeitungszyklus) | Auto: Das Werkzeug entscheidet (ein Gewindebohrer schneidet Gewinde, eine Bohrstange übernimmt das Aufbohren, ein Bohrer wählt nach der Tiefe im Werkstoff im Verhältnis zu seinem Durchmesser); oder Spot, Drill, Peck, Tap (rigid), Bore, Back bore, Tap (floating holder), Ream, Fine bore, Deep peck (full retract), Tap (rigid, chip break) |
| Durchgänge | Peck depth (Tiefe je Bohrhub) | Auto (nach dem Bearbeitungszyklus) |
| Durchgänge | Dwell at bottom (Verweilzeit am Grund) | 0 s |

Werkzeuge: Bohrer, Gewindebohrer oder Bohrstange.

In MCP (`add_operation`, `edit_operation` und `list_operation_types`) ist `top_z` die R-Ebene der Bohr-Bearbeitungszyklen: die Höhe, in der die Eilgangbewegung endet und die Vorschubbewegung beginnt, nicht die Bohrungsmündung. Ein neuer Bohrer-Arbeitsgang setzt `top_z` standardmäßig auf 2 mm über der Modelloberseite, damit das Werkzeug frei von der Fläche anfährt und ein Gewindebohrer einen Anlauf erhält. Wenn Sie die R-Ebene auf die Oberkante einer Bohrung legen, generiert CamCraft den Arbeitsgang trotzdem, gibt ihn über den Postprozessor aus und fügt einen Hinweis (`R plane on hole top:`) hinzu, der warnt, dass es keinen Anfahrabstand und keinen Anlauf für den Gewindebohrer gibt.

Auto misst die Tiefe jeder Bohrung ab ihrer Mündung, nicht ab der R-Ebene. Der Leerschnitt zwischen der R-Ebene und der Bohrung zählt nicht. Ein Bohrer verwendet bis zu einem Durchmesser Tiefe im Werkstoff den Bearbeitungszyklus Drill (`G81`), bis zu vier Durchmessern Peck mit Spanbruch (`G73`) und darüber hinaus Peck mit vollem Rückzug (`G83`). Wählen Sie **Deep peck (full retract)**, um `G83` bei jeder beliebigen Bohrung zu erhalten, zum Beispiel in einem schmierenden Werkstoff, in dem sich die Späne festsetzen.

Wählen Sie **Tap (rigid, chip break)** (`chip_break_tap` in MCP) für einen Gewindebohrer, der in einer tiefen Bohrung oder in einem langspanenden Werkstoff den Span brechen muss. Der Gewindebohrer schneidet eine **Peck depth**, fährt aus dem Gewinde zurück und schneidet weiter. Das ist nur auf einer CNC-Steuerung sicher, die die Arbeitsspindel und den Vorschub synchron hält, während der Gewindebohrer zurückfährt. Daher wird dieser Zyklus nie automatisch gewählt, und er braucht eine eingegebene Tiefe je Bohrhub: Auto wird abgelehnt, und die Meldung nennt dies ausdrücklich. Nur der Fanuc-Postprozessor schreibt ihn, als `Q` bei `G84` nach `M29 S`, und nur, wenn dessen Option **Rigid tap M29 before G84** eingeschaltet ist. Jeder andere Postprozessor lehnt den Arbeitsgang ab, nennt ihn dabei in der Meldung und schreibt keine Datei. Die CNC-Steuerung bestimmt, wie weit jeder Rückzug geht (ein kurzes Stück oder bis zur R-Ebene; Fanuc-Parameter 5200 Bit 5). Die Werkzeugbahn und die Simulation zeigen jeden Rückzug bis zur R-Ebene, also den längeren der beiden.

Beim Bohren wird eine nicht endliche Sprunghöhe, ein nicht endlicher Grund, Bohrhub oder ermittelter Grund abgelehnt, und die Meldung nennt den betreffenden Wert, bevor die Bohrhübe geplant werden. Ein Cross Drill (Querbohrung) prüft außerdem jeden Eilgang, der in den Vorschub übergeht, gegen den Rohteilradius und lehnt einen Eilgang ab, der die Arbeitsspindel kreuzt oder die Bohrerschneide innerhalb des Rohteilradius bringt.

Querbohrungen sind Arbeiten für angetriebene Werkzeuge: Sie erfordern eine Drehmaschine oder eine Dreh-Fräs-Maschine mit Revolverkopf. Auf einer Fräsmaschine sowie auf Plasma-, Wasserstrahl-, Laser-, Drahterosions- oder Senkerodiermaschinen lehnt **Generate** eine Querbohrung (Cross Drill) ab und nennt sie dabei beim Namen ("cross holes are live-tooling work - the mounted machine is a ... with no turret" (Querbohrungen sind Arbeiten für angetriebene Werkzeuge - die eingebaute Maschine ist eine ... ohne Revolverkopf)). **Detect holes** überspringt auf einer Fräsmaschine eine radiale Bohrung und meldet, wo sie liegt und was zu tun ist: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (die radiale Bohrung wurde übersprungen: Die Maschine ist eine Fräsmaschine ohne Revolverkopf - fertigen Sie sie mit dem Bohrer in einer Aufspannung, die zu ihr ausgerichtet ist).

Eine Querbohrung kann ein Modell mit verringerter Genauigkeit verwenden, wenn dessen Netzfehler noch eine positive Prüftoleranz übrig lässt. CamCraft vergrößert den erforderlichen Abstand, das Eintauchen, die Reichweite und den Sicherheitsabstand zum Werkzeughalter, um diesen Fehler zu berücksichtigen. Außerdem verschärft es die Prüfungen gegen das Bauteil und die Prüfungen der radialen Eilgänge. Wenn der Fehler die gesamte Toleranz aufbraucht, importieren Sie das Modell erneut mit einem höheren Schrittbudget.

Der Bearbeitungszyklus **Bore** (ein erweitertes Aufbohren: im Vorschub hinein, dann im Eilgang heraus) erfordert vor dem Rückzug einen Stopp der Hauptspindel. Heidenhain, TinyG und Carvera können das nicht und lehnen ihn daher ab, mit oder ohne Verweilzeit: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (das Aufbohren erfordert einen Stopp der Hauptspindel vor dem Rückzug im Eilgang - erweitertes Ausdrehen wird von diesem Postprozessor nicht unterstützt; abgelehnt, nicht ausgegeben). Gewöhnliches Bohren bleibt mit diesen Postprozessoren verfügbar. Wählen Sie einen anderen Postprozessor oder einen anderen Bearbeitungszyklus.

Die Bohrungserkennung hält koaxiale Löcher in getrennten Platten auseinander. Zwei Bohrungen, die über eine geschlossene Kavität hinweg fluchten (eine Wand, die breiter ist als die Wände auf beiden Seiten, sodass kein gerades Werkzeug sie von einem der beiden Enden erreicht), sind zwei Löcher, jedes eine Sacklochbohrung an der Kavität, und nicht eine abgesetzte Durchgangsbohrung quer durch die Luft.

Bei den Arbeitsgängen für Bohrer, Aufbohren und Gewinde hat jede Gruppe Start point (Startpunkt) und Exit point (Punkt des Werkzeugaustritts) eine Schaltfläche **Pick**: Ein Klick auf eine Bohrung trägt den Mittelpunkt dieser Bohrung ein. Ein Klick, der keine Bohrung trifft, trägt nichts ein, und die Statuszeile meldet dies. Ein Bohrer-Arbeitsgang, der Gewinde schneidet (**Tap (rigid)**, **Tap (floating holder)** oder Auto mit einem Gewindebohrer), lehnt eine Bohrung ab, die noch nicht gebohrt wurde. CamCraft liest das unbearbeitete Rohteil innerhalb des Kernkreises des Gewindes von oben bis zum tiefsten Punkt des Gewindebohrers und, wo das unbearbeitete Rohteil im Weg ist, das Rohteil, das die früheren Arbeitsgänge der Aufspannung übrig lassen. Eine noch geschlossene Bohrung wird abgelehnt und dabei benannt, mit ihrer Position, der Höhe, die im Weg steht, und dem zu bohrenden Kerndurchmesser: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (fügen Sie vor dem Gewindebohren einen Bohr-Arbeitsgang mit mindestens dem Kerndurchmesser ein, tiefer als der Gewindebohrer). Wenn vorher kein Schnitt erfolgt ist oder ein vorangehendes Programm nicht gelesen werden kann, gilt die Bohrung als nicht offen. Eine Aufspannung ohne Rohteil gilt nie als leerer Raum (Luft), daher kann dort nur das vorangehende Programm die Bohrung öffnen. Wird der Bohrer-Arbeitsgang hinter den Gewindebohrer verschoben, wird der Gewindebohr-Arbeitsgang als veraltet markiert.

Die Arbeitsgänge für Bohrer, Aufbohren und Gewinde melden nicht mehr bei jeder Bewegung eine Konturverletzung, wenn eine Sacklochbohrung eine dünne Bodenfläche hat, die über einer darunterliegenden Öffnung liegt, und das Werkzeug in die Bohrung passt. Die dünne Bodenfläche lässt die darunterliegende Öffnung nicht mehr als Wand der Bohrung erscheinen. Eine Wand, die in der Bohrung steht, etwa die Abflachung einer D-Bohrung, oder eine Bohrung im Modell, die enger als die deklarierte ist, hält den Postprozessor weiterhin an.

**Häufige Ablehnungen:** "no holes to drill" (keine Löcher für den Bohrer); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (die Spitze trifft hinter der Mündung auf Stahl, vor der verlangten Tiefe - passen Sie Tiefe und Größe an das Modell an); "tap leaves no thread core" (der Gewindebohrer lässt keinen Gewindekern übrig); ein Gewindebohrer in eine Bohrung, die nicht gebohrt ist.

## Aufbohren

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Ansicht einer Kreisinterpolation in einer Bohrung.](../../../operation-paths.svg#Bore)

**Zweck:** Ausräumen und Schlichten einer Bohrung mit einem Schaftfräser, der kleiner als die Bohrung ist. Die Strategie **Rings** führt den Schnitt weiter Bohrungen in konzentrischen Ringen aus, Ebene für Ebene: Auf jeder Ebene taucht das Werkzeug in der Mitte ein, radiale Schnittbewegungen öffnen jedes Ringband, und der letzte Ring schlichtet die Wand. Die Strategie **Helical** führt den Schnitt einer Zylindersenkung oder einer Bohrung bis zum doppelten Werkzeugdurchmesser ohne senkrechtes Eintauchen aus (siehe unten). Wählen Sie Aufbohren statt eines Ausdreh-Bearbeitungszyklus des Bohrer-Arbeitsgangs, wenn keine Bohrstange in der richtigen Größe vorhanden ist.

**Auswahl:** Bohrungen, gefunden mit **Detect holes**.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Stepdown (Helix pitch for Helical) (Schnitttiefe (Helix-Steigung bei Helical)) | 5 |
| Höhen | Bottom Z | eigene Bodenfläche jeder Bohrung |
| Durchgänge | Strategy (Strategie) | Rings (Ebene für Ebene) |
| Durchgänge | Spring pass (Leerschnitt, nur Helical) | aus |
| Durchgänge | Pass starts at (Durchgang beginnt bei; nur Rings) | Auto |
| Durchgänge | Stock to leave (Aufmaß) | 0 |
| Durchgänge | Tolerance (Toleranz) | 0.01 |

**Pass starts at** legt die Reihenfolge der Ringe auf jeder Ebene fest. **Auto** führt den Schnitt von der Mitte nach außen aus und endet an der Wand. Eine Bohrung hat keine Innenwand, daher ergibt **Inside** dieselbe Reihenfolge. **Outside** führt zuerst den Schnitt des Wandrings aus und arbeitet sich dann zur Mitte vor. Jede Ebene beginnt trotzdem mit dem Eintauchen in der Mitte.

**Häufige Ablehnungen:** "boring needs at least one hole" (das Ausdrehen erfordert mindestens eine Bohrung); "clearance plane below a hole entry" (Sicherheitsebene unter einem Bohrungseintritt).

Bei einer Sacklochbohrung richtet sich der Ringabstand nach der Reichweite des Fräsers an der Bodenfläche, sodass ein Torusfräser keinen inneren Materialsteg auf der Bodenfläche stehen lässt. Kleine Bohrungen behalten einen einzigen Ring, wenn sich dessen Bänder auf der Bodenfläche treffen. Eine Planung, die mehr als 4,096 Ringe benötigt, wird vor der Erzeugung abgelehnt; prüfen Sie die Größen von Bohrung und Werkzeug.

Die Seite Bore (Aufbohren) hat eine Gruppe **Entry**: senkrechtes Eintauchen (Standard), **Ramp** oder **Helix**. Die Winkel für Anfahrrampe und Helix begrenzen jede Abwärtsbewegung. Ein Eintauchen über Rampe oder Helix funktioniert bis hinunter zu einer Bohrung, die 0.025 mm weiter als das Werkzeug ist. Ein Arc-Eintauchen wird abgelehnt und dabei beim Namen genannt.

Ein **Ramp**-Eintauchen beim Aufbohren verläuft im Zickzack entlang der ersten radialen Schnittbewegung. Ein nicht gesetzter Eintauchwinkel bedeutet 3 Grad. Ein separater Winkel für den Leerweg macht es nicht steiler. Wenn die radiale Schnittbewegung zu kurz ist, gibt die Werkzeugbahn an, dass sie stattdessen ein senkrechtes Eintauchen mit dem Eintauchvorschub verwendet; auch der Rückweg nach unten zu einem Ring wird in den Hinweisen zum Eintauchen genannt.

### Strategie Helical

Setzen Sie **Strategy** auf der Registerkarte Passes auf **Helical**. Bei jeder Bohrung fährt das Werkzeug in der Sicherheitshöhe über die Bohrung und dann nach unten bis zur Eintauchhöhe über dem Werkstoff. Dann führt es den Schnitt als eine durchgehende Helix aus, mit der Schneide des Fräsers auf der fertigen Wand, von dort bis zur Bodenfläche der Bohrung. An der Bodenfläche fährt es einen vollen ebenen Kreis, um die Rampenstufe zu entfernen. Danach fährt es von der Wand weg zur Mitte und führt den Rückzug aus. **Spring pass** fügt einen zweiten Kreis an der Bodenfläche ohne zusätzliche Tiefe hinzu. Bei einer Durchgangsbohrung läuft die Helix um das Durchbruchmaß über die Bodenfläche hinaus weiter.

Die Registerkarte Heights nennt die Schnitttiefe **Helix pitch**: den Höhenverlust je Umdrehung der Helix. **Climb milling** auf der Registerkarte Feeds legt die Richtung fest (Gleichlauffräsen ist gegen den Uhrzeigersinn, G3). Die Helix verwendet den Rampenvorschub der Registerkarte für den Anfahrweg (Lead-in), wenn Sie einen festlegen, andernfalls den Schnittvorschub. Wenn die Begrenzung **Engagement** der Registerkarte für den Anfahrweg eingeschaltet ist, werden der Vorschub der Helix und der Vorschub des ersten Kreises an der Bodenfläche auf die Begrenzung skaliert, und die Hinweise zur Werkzeugbahn geben dies an. Der Leerschnitt behält den Schnittvorschub. Die Leerwege zwischen den Ebenen aus der Registerkarte für den Anfahrweg gelten nicht, weil die Helix keine Ebenen hat.

Eine einzelne Helix räumt die Bodenfläche nur dann vollständig, wenn die innere Kante des Fräsers die Mitte erreicht. Bei einem flachen Schaftfräser ist die größte Bohrung doppelt so groß wie der Werkzeugdurchmesser (zuzüglich des doppelten Aufmaßes): Ein Ø6-Schaftfräser führt den Schnitt in Bohrungen bis Ø12 aus. **Detect holes** überspringt eine Bohrung mit größerem Durchmesser und nennt sie. Verwenden Sie für diese Bohrung die Strategie Rings oder ein größeres Werkzeug.

Ein Fräser, der nicht über Mitte schneidet, hat an seiner Achse einen nicht schneidenden Kern (ein Viertel seines Durchmessers, dieselbe Regel wie beim senkrechten Eintauchen). Die Helix erfasst die Achse der Bohrung nur dann mit dem Schnitt, wenn der Wandkreis mindestens so weit von ihr entfernt bleibt. Die kleinste Bohrung für einen solchen Fräser ist daher sein Durchmesser plus die Hälfte seines Durchmessers (zuzüglich des doppelten Aufmaßes): Ø9 mit einem Ø6-Schaftfräser. Ein über Mitte schneidendes Werkzeug hat keine solche Grenze.

**Pass starts at** gilt nicht für die Strategie Helical, weil eine einzelne Helix je Bohrung keine Reihenfolge von Ringen hat. Belassen Sie es auf **Auto**.

Beispiel: eine M6-Zylindersenkung, Ø11 x 7 tief, mit einem flachen Ø6-Schaftfräser und einer Helix-Steigung von 1 mm. Das Werkzeug beginnt die Helix 2 mm über dem Werkstoff (die Standard-Eintauchhöhe) und macht neun Umdrehungen bis zur Bodenfläche. Dann folgt ein Schnitt als Kreis an der Bodenfläche.

**Ablehnungen bei Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (die Bohrung ist zu weit für eine einzelne Helix mit diesem Fräser: Die Helix lässt an der Bodenfläche einen Kern stehen); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (die Helix in der Bohrung fällt steiler als fünfzehn Grad ab: Setzen Sie die Schnitttiefe (die Helix-Steigung) auf den genannten Wert oder kleiner) (der Wert ist abgerundet, sodass Sie ihn wie angezeigt eingeben können). Eine Helix, die steiler als 15 Grad ist, kommt einem senkrechten Eintauchen nahe. Sie tritt in einer Bohrung auf, die nur wenig weiter als das Werkzeug ist. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (die Bohrung ist zu klein für eine Helix mit einem Fräser, der nicht über Mitte schneidet); "Pass starts at ... is not available with the Helical strategy" (Pass starts at ist mit der Strategie Helical nicht verfügbar, betrifft den Beginn des Durchgangs).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
