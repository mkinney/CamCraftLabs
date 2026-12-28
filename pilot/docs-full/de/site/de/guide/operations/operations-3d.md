+++
title = "Arbeitsgänge für das 3D-Fräsen"
description = "Ein Abschnitt je Art des 3D-Fräsens: wofür sie dient, ihre wichtigsten Einstellungen und Standardwerte, was sie auswählt und welche Ablehnungen Ihnen am wahrscheinlichsten begegnen."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Diese Seite ist die Referenz für die Arten in der Gruppe **Milling 3D** des Menübands [Arbeitsgänge](@/guide/operations/_index.md): 3D-Tasche, 3D-Schlichten und Entgraten. Die Registerkarten selbst und was ein Klick auswählt, finden Sie auf jener Seite; was eine Ablehnung allgemein bedeutet, steht unter [Eine Ablehnung lesen](@/guide/reference/refusals.md).

Längen sind in mm angegeben (in Zoll in einem Zoll-Dokument), Vorschübe in mm/min (in/min). Mit den folgenden Vorgaben beginnt ein neu erstellter Arbeitsgang: Vorschub 1200, Vorschub beim Eintauchen 300, Gleichlauffräsen ein, Sicherheitshöhe 25 über der Oberseite des Rohteils, oberes Ende an der Oberseite des Modells, unteres Ende an der Unterseite des Modells, Schnitttiefe 5 und seitliche Zustellung 3. Ein Arbeitsgang, dessen Art geändert wurde, behält die Zahlen, die er bereits hatte. Eine neue 3D-Tasche, die mit einem Werkzeug erstellt wird, bemisst ihre Helix zum Eintauchen auf 0.4 x den Werkzeugradius, auf 0.01 mm gerundet und auf den Werkzeugradius begrenzt. Ohne Werkzeug ist der anfängliche Helixradius 1.

Die drei Arten arbeiten vom Modell selbst aus: Ihr Arbeitsbereich ist der Schatten des Modells von oben gesehen, und die Ebenen, Oberflächen und Kanten stammen aus den Facetten des Modells. Entgraten kann seine Kantenmenge mit ausgewählten Ketten einschränken, wie unten beschrieben. 3D-Tasche und 3D-Schlichten verwenden die Boundary-Einstellungen (Begrenzung) auf der Registerkarte Geometry (Einschluss, Versatz, zusätzliche Begrenzungen), um einen kleineren Bereich zu bearbeiten; **3D Pocket** unterstützt außerdem mit **Do not touch** geschützte Flächen und Kanten (Schneiden, Schaft und Werkzeughalter bleiben bei jedem Schnitt, jedem Eintauchen, jedem Anheben bei Offset shells, jedem Restmaterial-Durchgang und jedem Leerweg im Eilgang im eingestellten **Clearance** plus **Stock to leave** davon frei; die geschützten Elemente werden im Ansichtsfenster hervorgehoben, solange sie ausgewählt sind). Entgraten hat keinen Bereich, der begrenzt werden könnte.

**Inkompatible Änderung des Dateiformats:** Der Schutz Do not touch verwendet die Projektformatversion 73. Programmversionen, die nur Version 72 oder früher lesen, lehnen die neuere Datei ab, statt den Schutz zu verwerfen. Ältere Projekte werden mit leerem Schutz geladen. Bewahren Sie eine ältere Kopie auf, wenn Sie eine ältere Programmversion benötigen.

In einer am Bauteil ausgerichteten Aufspannung zum Fräsen lesen **3D Pocket**, **3D Adaptive** und **3D Finish** das Modell, die Höhen und die Bereichseinstellungen im Koordinatensystem dieser Aufspannung. Ausgewählte Ausgangsflächen und die Boundary-Einstellungen (Begrenzung) werden dort unterstützt. Dies aktiviert weder das Schwenken der Arbeitsebene eines Arbeitsgangs noch andere nicht verifizierte Arten; diese werden weiterhin mit einer Meldung abgelehnt, die sie benennt. Siehe [Aufspannungen](@/guide/set-up/setups.md).

Jede Art prüft ihr Werkzeug: 3D-Tasche schneidet mit einem flachen Schaftfräser, Kugelkopffräser oder Torusfräser, 3D-Schlichten mit einem Kugelkopffräser (oder, nur in seinem Muster Waterline, mit einem flachen Schaftfräser oder Torusfräser), Entgraten mit einem Fasenfräser. Ein falsches Werkzeug wird mit einer Meldung abgelehnt, die es benennt ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), und bei einem Dokument ohne geeignetes Werkzeug werden Sie aufgefordert, der Werkzeugbibliothek eines hinzuzufügen.

Blau zeigt den Verfahrweg des Arbeitsgangs; gestricheltes Orange zeigt Anfahrt und Rückzug; Grau zeigt das Werkstück. Diese Schemazeichnungen sind keine erzeugten NC-Werkzeugbahnen und haben keinen Maßstab.

<a id="3d-pocket"></a>

## 3D-Tasche

<!-- catalog:examples:start -->
**Beispielfälle**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Ansicht von Durchgängen beim Schruppen auf aufeinanderfolgenden Ebenen um ein 3D-Modell.](../../../operation-paths.svg#Pocket3D)

**Zweck:** Schruppen eines 3D-Bauteils Ebene für Ebene, von Top Z bis hinunter zu Bottom Z. Auf jeder Ebene räumt das Werkzeug um das Material herum, das darüber steht, sodass die Ebenen der Form des Modells folgen und nicht einer einzigen flachen Bodenfläche. Wählen Sie diese Art statt 2D-Tasche, wenn das Bauteil eine 3D-Form ist, und lassen Sie Rohteilmaterial stehen, das ein 3D-Schlichten abnimmt.

**Auswahl:** keine erforderlich; das Schruppen erfolgt um das ganze Modell herum. Arbeitsgänge, die im Programm davor liegen, werden berücksichtigt: Es wird nur dort geschnitten, wo nach ihnen noch Material steht.

Eine Werkzeugbahn zum Schruppen über das ganze Modell räumt bis zum Umriss des Rohteils, einschließlich Rohteilbereichen weit außerhalb der Silhouette des Modells. An einer seitlich offenen Kerbe fährt sie über die offene Kante hinaus, damit kein Materialsteg in Breite des Werkzeugradius stehen bleibt. Andere Teile bleiben geschützt; eine Werkzeugbahn, die in eines davon schneidet, erzeugt eine Warnung und kann nicht an den Postprozessor ausgegeben werden. Ausgewählte und durch Boundary (Begrenzung) gesteuerte Bereiche behalten ihre angegebenen Grenzen. **3D Adaptive** verwendet dieselbe Werkzeugbahn zum Schruppen mit seiner adaptiven Strategie.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Stepdown (Schnitttiefe) | 5 |
| Höhen | Hop below clearance (Retract Z): Sprung unterhalb der Sicherheitshöhe (Rückzug Z) | aus: Jeder Leerweg steigt auf Clearance Z (Sicherheitshöhe) |
| Durchgänge | Stepover (Zeilenabstand) | 3 |
| Durchgänge | Stock to leave (Aufmaß) | 0 |
| Durchgänge | Strategy (Strategie) | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Durchgänge | Pass starts at (Durchgang beginnt bei) | Auto (Inside, Outside: wird von Waterline, Offset rings (Versatzringen) und den Rückfallebenen von Adaptive gelesen) |
| Durchgänge | Optimale Last (% von D) | etwa 14.6 (von Adaptive und Versatzringen verwendet) |
| Durchgänge | Method (Methode; nur Adaptive) | Spirale (Trochoidal) |
| Durchgänge | Offset shells (Versatzschalen) | aus |
| Durchgänge | Restmaterial-Schruppen | aus |
| Durchgänge | Feed optimization (Vorschuboptimierung) | aus |
| Anfahrweg / Abfahrweg | Entry (Eintauchen) | Helix, Radius passend zum Werkzeug (1 ohne Werkzeug); Plunge (Eintauchen), Ramp (Rampe) und Arc (Bogen) sind ebenfalls verfügbar |
| Anfahrweg / Abfahrweg | Between passes / Between levels (Zwischen Durchgängen / Zwischen Ebenen) | Keep down / Clearance plane (unten bleiben / Sicherheitsebene) |

Adaptive plant jede Ebene mit konstanter Last; eine Ebene, die sein Planer ablehnt, wird mit Offset rings (Versatzringen) geschnitten, und die Werkzeugbahn weist darauf hin. Eine solche Ebene beginnt ihre Ringe dort, wo **Pass starts at** es vorgibt (Inside oder Outside); mit Auto behält sie die Reihenfolge der Versatzringe bei, und ein Hinweis zur Werkzeugbahn nennt die Seite. Unter Adaptive wählt **Method** Spiral oder Trochoidal. Trochoidal räumt jede Ebene mit Schleifen, die innerhalb des Bereichs dieser Ebene bleiben. Die Schleifen tauchen mit ihrer eigenen Bohrungshelix ein und sind über die Arbeitsebene für den Rückzug verbunden, daher werden auf einer trochoidalen Ebene die Einstellungen Entry und die Einstellungen für Leerwege nicht gelesen. Eine Ebene, die die Schleifen nicht schneiden können, wird nach dem Spiralplan geschnitten, und die Werkzeugbahn nennt ihr Z. Offset shells (Versatzschalen) und Rest roughing (Restmaterial-Schruppen) behalten die Versatzringe bei. Mit **Offset shells** folgen die Ringe zwischen den Ebenen der Oberfläche des Modells, sodass eine steile Wand wie mit Waterline statt als Treppe geschnitten wird. **Rest roughing** ergänzt eine abschließende Stufenfolge mit halbem Schritt für das, was die Ebenen stehen lassen. **Feed optimization** verlangsamt Schnitte mit größerem Eingriff unter den programmierten Vorschub (niemals darüber).

**Der größte Arbeitseingriff.** Ein größerer Arbeitseingriff, als die Spitze des Werkzeugs räumt, lässt Grate zwischen den Zeilen von Zigzag und Auto stehen oder einen Zapfen in der Mitte der Ringe von Waterline. Die Grenze hängt daher von der Spitze ab, und Ringe nehmen den halben Arbeitseingriff der Zeilen:

| Tool | Zigzag und Auto | Waterline |
|---|---|---|
| Flacher Schaftfräser | der Durchmesser | der halbe Durchmesser |
| Torusfräser | die ebene Stirnfläche (der Durchmesser abzüglich zweier Eckenradien) oder 0.6 des Durchmessers, je nachdem, was größer ist | die Hälfte davon |
| Kugelkopffräser | 0.6 des Durchmessers | 0.3 des Durchmessers |
| Fräser mit Wendeschneidplatten und einem Einstellwinkel unter 90 Grad | die ebene Stirnfläche an der Spitze: 48.4 mm beim 45-Grad-Fräser zum Planfräsen, obwohl sein angegebener Durchmesser 60 mm beträgt | die halbe ebene Stirnfläche an der Spitze: 24.2 mm |

Ein Kugelkopffräser oder ein Torusfräser mit großem Eckenradius lässt an seiner Grenze Grate von höchstens einem Zehntel seines Durchmessers stehen.

Ein größerer Arbeitseingriff wird abgelehnt, und die Meldung nennt ihn beim Namen ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (der Arbeitseingriff lässt Streifen stehen, die das Werkzeug nicht erreichen kann; höchstens der genannte Wert für die Strategie)). Rotary Offset und Multi-Axis Rough haben dieselben Grenzen.

Wenn **3D Adaptive** auf Versatzringe zurückfällt, wird die Warnung **Adaptive fell back to Offset rings** ausgegeben, die für jede Rückfallebene (und jeden Bereich) eins zählt. Der Status auf der Seite des Arbeitsgangs listet jeden Rückfallhinweis unter der Warnung auf: Die Hinweise nennen jeden Bereich und warum der adaptive Planer ihn nicht schneiden konnte. Zum Beispiel behält eine Versatzschale (Offset shells) die Versatzringe bei, weil die angehobenen Rückwege des adaptiven Plans auf einer planen Fläche nachgewiesen sind. Die Rückfallwarnung ist nur ein Hinweis: **Der Postprozessor-Lauf wird nicht zurückgehalten**, weil die Ringe trotzdem verifiziert werden. Eine Warnung vor einer Kollision oder Konturverletzung sperrt weiterhin die Ausgabe über den Postprozessor. Um den Plan zu ändern, prüfen Sie den genannten Bereich, passen Sie dessen Strategie oder Parameter an und generieren Sie dann neu.

**Leerwege neben stehen gebliebenem Rohteilmaterial.** Wo ein früherer Arbeitsgang Rohteilmaterial an einer Wand stehen gelassen hat (zum Beispiel ein Aufmaß oder weil ein Werkzeug für eine Ecke zu breit ist), fährt ein Leerweg, der neben dieser Wand abwärts führt, nicht im Eilgang hindurch. Er fährt mit Eilgangbewegungen bis knapp über das stehen gebliebene Rohteilmaterial hinunter und fährt auf derselben Linie mit dem Vorschub zum Eintauchen weiter. Bei einem Kugelkopffräser oder Torusfräser zählt auch die Ecke des Werkzeugs: Ein Eilgang, dessen gerundete Ecke das stehen gebliebene Rohteilmaterial neben der Wand durchstreifen würde, wird auf dieselbe Weise im Vorschub gefahren. Die Hinweise zur Werkzeugbahn weisen darauf hin, und Verify lehnt einen Eilgang durch solches Rohteilmaterial, der noch in einem Programm verblieben ist, mit einer Meldung ab, die ihn benennt.

**Häufige Ablehnungen:** "nothing to cut: the model fills the pocket at every level" (nichts zu schneiden: Das Modell füllt die Tasche auf jeder Ebene); "nothing left to cut - the operations ahead in the program already machined this area" (nichts mehr zu schneiden: Die Arbeitsgänge davor im Programm haben diesen Bereich bereits bearbeitet); "helix radius must be positive and at most the tool radius" (der Helixradius muss positiv und darf höchstens so groß wie der Werkzeugradius sein); "optimal load must be in (0, 50] % of the tool diameter" (die optimale Last muss in diesem Bereich des Werkzeugdurchmessers liegen); "retract plane sits inside the material" (die Arbeitsebene für den Rückzug liegt im Material).

Wenn noch Platz bleibt, der Fräser aber nicht hineinpasst, nennt die Ablehnung den Werkzeugdurchmesser und das Aufmaß. Verwenden Sie ein kleineres Werkzeug oder verringern Sie das Aufmaß nur, wenn der Auftrag es zulässt. Das unterscheidet sich von einem Modell, das jede Ebene ausfüllt, wo es nichts zu räumen gibt.

Vor dem Generieren einer aufrechten 3D-Tasche prüft CamCraft, ob ein breiterer Schaft oder Werkzeughalter bei **Bottom of Part Z** Material erreichen würde. Auch eine Berührung wird abgelehnt. Die Meldung nennt das Werkzeug und den betroffenen Abschnitt von Schaft oder Werkzeughalter: Setzen Sie Bottom of Part Z höher oder verwenden Sie ein Werkzeug mit größerer Reichweite. Diese vorsichtige Tiefenprüfung rechnet weder seitlichen Platz noch früher abgetragenes Material an, sodass ein tiefer Auftrag auch dort abgelehnt werden kann, wo seitlich Sicherheitsabstand vorhanden zu sein scheint.

3D-Tasche akzeptiert einen Startpunkt und einen Punkt für den Werkzeugaustritt. Jede Ebene taucht auf ihrem ersten Ring an dem Punkt ein, der dem Startpunkt am nächsten liegt. Zickzack-Zeilen beginnen an ihrem näher liegenden Ende. Der Arbeitsgang endet auf seinem letzten Ring an dem Punkt, der dem Punkt für den Werkzeugaustritt am nächsten liegt. Eine unmögliche Auswahl wird mit einer Meldung abgelehnt, die sie benennt. Adaptive und Rest roughing (Restmaterial-Schruppen) lehnen die Auswahl dieser Punkte mit einer Meldung ab, die sie benennt.

Eine runde Ebene unter Adaptive erhält die kurze Spirale. Rundungsrauschen des Versatzes im Umriss führt nicht mehr zu einem dreimal zu langen Plan.

Ein Restmaterial-Arbeitsgang (3D-Tasche, mehrachsiges Schruppen, Restmaterial-2D-Tasche oder 2D Adaptive) simuliert die davor liegenden Arbeitsgänge in seinem Hintergrundauftrag. Die GUI und MCP-Aufrufe reagieren weiterhin, während der Arbeitsgang vorbereitet wird.

Wenn ein Durchgang innerhalb einer Ebene nach einem Sprung über Retract Z oder Clearance Z neu beginnt (zum Beispiel auf der anderen Seite einer Insel), prüft CamCraft, ob eine frühere gerade Schnittbewegung in dieser Tiefe oder darunter bereits über den Neustartpunkt gefahren ist und damit nachweist, dass die gesamte Werkzeugscheibe frei ist (Bögen weisen nicht nach, dass die gesamte Scheibe frei ist). Wenn nicht nachgewiesen ist, dass die gesamte Scheibe frei ist, und **Entry** nicht **Plunge** ist, probiert CamCraft die folgenden Abwärtsbewegungen in dieser Reihenfolge, ohne eine frühere Bewegung zu kreuzen oder in volles Material einzutauchen: das eigene **Entry** des Arbeitsgangs (**Helix**, **Ramp** oder **Arc**) von der darüber liegenden Schnittebene aus; eine Zickzack-Rampe entlang des Durchgangs (Hinweis `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); oder ein gerades Eintauchen (Hinweis `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Wenn **Entry** bei einem Werkzeug mit Zentrumsschnitt auf **Plunge** steht oder wenn nachgewiesen ist, dass die gesamte Scheibe frei ist, taucht der Neustart ohne Hinweis ein.

Ist beim Werkzeug **Centre cutting** ausgeschaltet, wird bei einem Wiederansatz eines Durchgangs innerhalb einer Ebene außerdem geprüft, ob frühere Schnittbewegungen auf oder unter dieser Tiefe den Kern des Werkzeugs freigeräumt haben (innerhalb des halben Werkzeugradius bzw. eines Viertels des Werkzeugdurchmessers um die Achse des Wiederansatzes). Steht der Kern noch im vollen Material, versucht CamCraft eine **Helix** oder eine Zickzack-Rampe entlang des ersten Schnitts und lehnt den Arbeitsgang unter Nennung seines Namens ab, wenn keine von beiden Platz findet (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Haben frühere Schnitte den Kern freigeräumt, versucht CamCraft trotzdem zuerst eine saubere **Helix** oder **Ramp**; findet keine von beiden Platz, lehnt es den Arbeitsgang nicht ab, sondern lässt das Werkzeug über dem freigeräumten Kern eintauchen, mit dem Hinweis `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Ausgewählte Flächen begrenzen das Räumen.** Eine 3D Pocket mit Flächenauswahl räumt nur den Grundriss der ausgewählten Flächen, der so ermittelt wird, wie 3D Finish ihn ermittelt, und auf den Bearbeitungsbereich beschnitten wird. Eine Auswahl, die das Räumen nicht begrenzen kann, wird mit einer Meldung abgelehnt, die sie benennt, und nicht als das ganze Modell gelesen: keine Fläche, eine entlang der Werkzeugachse nur von der Kante gesehene Wand, eine Auswahl auf mehreren Modellen oder ein Grundriss außerhalb des Bearbeitungsbereichs. Eine 3D Pocket ohne Auswahl oder mit Auswahl des gesamten Objekts räumt das ganze Modell. Bei einer zum Bauteilrand offenen Tasche geht der Schnitt über die offene Kante hinaus, wie bei 2D Pocket; eine Kerbe, die schmaler als das Werkzeug ist, wird mit einer Meldung abgelehnt, die sie benennt.

**Ein Werkzeug, das nicht über Mitte schneidet (ein Fräser zum Planfräsen).** CamCraft taucht in jede Ebene in dieser Reihenfolge ein: aus dem Leerschnitt, frei vom Bauteil, dann seitliches Einfahren im Vorschub; andernfalls über eine Rampe; niemals durch Eintauchen ins Metall. Eine 3D Pocket über das ganze Modell taucht bei jedem solchen Werkzeug in jede Ebene durch Eintauchen im Leerschnitt außerhalb des Rohteils ein, und zwar bei Adaptive-Plänen sowie bei Versatzringen und Waterline mit Start **Outside**. **Stock to leave** verbreitert diesen Leerschnittbereich, sodass auch bei stehen gelassenem Aufmaß noch aus dem Leerschnitt in eine Ebene eingefahren wird. Innerhalb einer Ebene geht ein Wiederansatz eines Durchgangs nach einem Abheben zuerst am nächstgelegenen Ende eines früheren geraden Schnitts, innerhalb eines Werkzeugdurchmessers, nach unten, wo die Kreisfläche des Werkzeugs bereits freigeräumt ist, und fährt von dort im Vorschub ein; wo kein solches Ende nachgewiesen ist, gilt die obige Regel für das Eintauchen. Ein Leerweg zum Verbinden oder Wiederansetzen kreuzt niemals eine Vorschubbewegung, die bereits auf der Tiefe der Ebene ausgeführt wurde. Das Werkzeug darf auch dort eintauchen, wo das vorausgehende Programm (oder der eigene Restmaterial-Abschnitt des Arbeitsgangs in seinem groben Durchgang) alles unter der Kreisfläche des Werkzeugs abgeräumt hat. So taucht ein Fräser zum Planfräsen beim Schlichten nach dem Schruppen dort, wo das Schruppen das Rohteil abgeräumt hat, gerade ein, statt von oben über eine Rampe einzufahren.

Bei Versatzringen und Waterline-Ebenen mit Start **Outside** wird ein Ring, den der Leerschnittbereich neben dem Rohteil erreicht, von der Seite angefahren: Das Werkzeug fährt im Leerschnitt neben dem Rohteil nach unten und fährt auf einem geraden Anfahrweg von der nächstgelegenen Kante des Rohteils ein, anstelle einer Rampe oder einer Helix. Der Anfahrweg wird nur dort verwendet, wo er nachweislich frei gegenüber dem gesamten Umriss des Rohteils ist und den eigenen Schnitt der Ebene nicht kreuzt; andernfalls behält der Ring die oben beschriebene Art des Eintauchens. Die Ringe dieser Ebenen werden vom Postprozessor als angepasste Bögen ausgegeben, nicht als viele kurze Linien.

Ist **Entry positions (pre-drilled)** eingeschaltet, erfolgt das Eintauchen auf jeder Ebene der einfachen Stufenfolge gerade nach unten in eine nachgewiesene Bohrung eines Drill-Arbeitsgangs, der in derselben Aufspannung vorausgeht; siehe [Vorgebohrtes Eintauchen](@/guide/operations/operations-2d.md#pre-drilled-entry).

![CamCraft 3D-Taschenfräsen: Schruppen auf Waterline-Ebenen räumt das Rohteil über einer gewölbten Kuppelfläche ab](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Beispielfälle**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Ansicht paralleler Durchgänge zum Schlichten, die einer gekrümmten Oberfläche folgen.](../../../operation-paths.svg#Finish3D)

**Für:** das Schlichten von 3D-Oberflächen mit einem Kugelkopffräser auf eine vorgegebene Toleranz. Eine einzige Art von Arbeitsgang enthält jedes Muster zum Schlichten; wählen Sie das Muster nach der Geländeform. Verwenden Sie es, nachdem eine 3D Pocket das Bauteil geschruppt hat.

**Auswahl:** keine erforderlich; die Werkzeugbahn deckt das ganze Modell ab. Mit Einstellungen zur Begrenzung wird die Werkzeugbahn über das ganze Modell auf den Bereich beschnitten, und sie verlässt ihn und tritt wieder ein über die Sicherheitsebene.

**Do not touch** unter **Geometry > Boundary > Boundaries** schützt auch bei 3D Finish Modellflächen oder Kantenketten. Wählen Sie **Pick protected**, wählen Sie die Elemente aus, wählen Sie **Done**, stellen Sie **Clearance** ein und dann **Apply**. CamCraft schränkt den Bereich zum Schlichten so ein, dass die gesamte Werkzeugbaugruppe (Schneiden, Schaft und Werkzeughalter) von den Schnitttiefen bis hinauf zur Sicherheitsebene frei bleibt. Der Sicherheitsabstand wird zu einem positiven **Stock to leave** addiert. Die abschließende Prüfung umfasst Schnitte, das Eintauchen, Abhebebewegungen und Verbindungen im Eilgang; eine unsichere Werkzeugbahn wird abgelehnt und kann nicht über den Postprozessor ausgegeben werden. Geschützte Elemente bleiben hervorgehoben, solange der Arbeitsgang ausgewählt ist.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Höhen | Top Z / Bottom Z | Modelloberseite / Modellunterseite: die Ebene des ersten Rings und die der letzten Zustellstufe |
| Höhen | Hop below clearance (Retract Z): Sprung unterhalb der Sicherheitshöhe (Rückzug Z) | aus |
| Durchgänge | Pattern (Muster) | Parallel |
| Durchgänge | Cusp height (Rautiefe) | 0.05 |
| Durchgänge | Chord tolerance (Sehnentoleranz) | Auto: ein Viertel der Rautiefe |
| Durchgänge | Stepover (Zeilenabstand) | Auto: aus Rautiefe und Werkzeug nach der Rautiefenformel |
| Durchgänge | Minimum step (Mindestschritt) | Auto |
| Durchgänge | Ramp between lines / Ramp ring entries (Rampe zwischen den Zeilen / Rampe beim Eintauchen in Ringe) | aus / aus |
| Durchgänge | Rampenwinkel (beim Fahren einer Rampe) | 45° |
| Durchgänge | Steep stepover (Zeilenabstand in Steilbereichen; nur Steep and shallow) | Auto |
| Durchgänge | Reference ball (Referenzkugel; nur Pencil) | Keine: jede konkave Ecke |
| Feeds (Vorschübe) | Boundary pass first (Durchgang an der Begrenzung zuerst; nur Parallel) | aus |
| Feeds (Vorschübe) | Boundary feed (Vorschub an der Begrenzung; mit dem Durchgang an der Begrenzung) | Auto: der Vorschub des Arbeitsgangs |

**Boundary pass first** führt vor den Zeilen des Parallel-Rasters einen Schnitt in einem Durchgang entlang des Rasterrandes aus, mit dem **Boundary feed**. Jede Zeile beginnt dann in Werkstoff, den der Durchgang bereits geschnitten hat, sodass sie nur ihren Zeilenabstand abträgt. Der Durchgang folgt dem Rechteck um die Rasterzeilen. Er hat diese Grenzen:

- Er läuft nur mit dem Muster Parallel. Jedes andere Muster wird abgelehnt, solange das Kontrollkästchen aktiviert ist.
- Er benötigt ein Werkzeug mit Kugelkopf. Ein flacher Schaftfräser oder ein Torusfräser wird abgelehnt, solange das Kontrollkästchen aktiviert ist.
- Das Rechteck muss der Rand des Bereichs sein, in dem die Zeilen den Schnitt ausführen. Ein runder oder L-förmiger Bereich oder eine Richtung, die gegenüber den Seiten des Bereichs gedreht ist, wird abgelehnt: Der Durchgang würde einen Teil des Randes ungeschnitten lassen. Die Meldung nennt den Punkt, den der Durchgang nicht erreicht.
- Startpunkte und Punkte für den Werkzeugaustritt werden abgelehnt, solange das Kontrollkästchen aktiviert ist.
- Einstellungen zur Begrenzung, ausgewählte Flächen und Elemente aus **Do not touch** beschneiden den Durchgang wie jede andere Bewegung. Der Durchgang folgt nicht dem Rand, den sie bilden. Greift ihr Schnitt in das Raster ein, wird der Arbeitsgang abgelehnt, solange das Kontrollkästchen aktiviert ist: Lockern Sie diese Einschränkungen oder deaktivieren Sie das Kontrollkästchen.

Deaktivieren Sie das Kontrollkästchen, um den Arbeitsgang ohne den Durchgang zu erzeugen.

**Chord tolerance** begrenzt den Fehler, wenn angepasste Linien und Bögen dem Modell folgen. Sie ist unabhängig von **Cusp height**, womit der Abstand der Durchgänge gesteuert wird. Die Zeile ist bei Pencil, Corner und Geodesic ausgeblendet, da diese die Einstellung nicht verwenden.

Bei Mustern, die nach den Durchgängen im flachen Bereich Ringe an den Wänden hinzufügen, ist **Passes > Steep flanks** standardmäßig auf **Waterlines** eingestellt. Wählen Sie **Leave uncut** (`waterlines: false`), um die Ringe auf Flanken auszulassen, die steiler als 45° sind. Der Arbeitsgang warnt, dass die steilen Flanken ungeschnitten bleiben. Prüfen Sie das verbleibende Rohteil vor dem nächsten Arbeitsgang. Die Erzeugung lehnt den Arbeitsgang ab, wenn es keinen Schnitt im flachen Bereich gibt. Waterline, Blend und Morph erfordern die Ringe.

**Fill openings** ist standardmäßig **Off**: Die Werkzeugbahn folgt dem Modell mitsamt Löchern. Geben Sie eine Breite an, werden geschlossene Löcher und Taschen, in die eine Scheibe dieser Breite nicht eindringen kann, an ihrem Rand mit einem Deckel abgedeckt, sodass die Durchgänge darüber hinwegfahren und ihre Wände ungeschnitten bleiben. Der Deckel folgt der umgebenden Oberfläche über die Öffnung hinweg, sodass die Durchgänge darüber glatt bleiben. Wo der Rand für diese Anpassung zu hoch oder zu breit ist oder zu wenige Punkte hat, behält die Öffnung einen ebenen Deckel, und der Hinweis zur Werkzeugbahn nennt, bei wie vielen dies der Fall war. Die Prüfung auf Konturverletzungen verwendet weiterhin das echte Modell. Geodesic, Pencil und Corner können keine Öffnungen füllen und werden unter Nennung ihres Namens abgelehnt; löschen Sie den Wert in **Fill openings** oder wählen Sie ein anderes Muster.

Ist **Ramp ring entries** eingeschaltet, führt eine Ringrampe, die nicht erzeugt werden kann, zur Ablehnung des Arbeitsgangs; sie wird nicht durch gerades Eintauchen ersetzt, weil nichts nachweist, dass das Eintauchen am verbleibenden Rohteil frei vorbeigeht. Die Ablehnung nennt die Höhe der abgelehnten Rampe ("ramp entry at z ... refused"). Verwenden Sie eine nachweislich freie Anfahrt oder eine andere Strategie zum Schlichten.

**Gap link** (`gap_link`) legt fest, wie 3D Finish eine Lücke zwischen Bahnabschnitten auf der Oberfläche überquert. **Jump**, die Voreinstellung, behält den Sprung mit Rückzug bei. **Straight** versucht eine Verbindung im Vorschub auf den Höhen der Werkzeugspitze an den Enden der Bahnabschnitte und prüft die entlang dieses Weges bewegte Kugel gegen das Modell. Wo diese Linie einen Schnitt ins Modell verursachen würde, behält CamCraft die Jump-Verbindung bei. Straight garantiert daher keinen durchgehenden Vorschub über jede Lücke. Diese Wahl gilt für die Rasterbahnen; geodätische Ringe behalten ihre Sprünge. Ältere Projekte behalten Jump bei.

Ist **Hop below clearance (Retract Z)** eingeschaltet, verläuft eine Verbindung zwischen zwei Ringen auf derselben Ebene auf der Rückzugshöhe. CamCraft prüft diese Verbindung mit der entlang des Weges bewegten Kugel gegen das Modell. Würde die Verbindung das Modell berühren, verläuft sie stattdessen auf der Sicherheitshöhe. Nur die Höhe dieser Verbindung ändert sich. Eine Verbindung, die am Modell frei vorbeigeht, behält die Rückzugshöhe. Die Abwärtsbewegung zum nächsten Ring wird ab der Höhe geprüft, die die Verbindung verwendet.

Bei einem Kugelkopffräser gibt es keine Schnitttiefe je Durchgang (Stepdown): Die Ebenen senken sich jeweils um 2 x sqrt(Werkzeugradius x Cusp height), sodass die Rautiefe unter der Kugel ungefähr der Cusp height entspricht (bei einer groben Cusp height etwas mehr).

**Schaftfräser mit flacher Stirn oder Torusfräser (nur Waterline).** Wählen Sie das Muster Waterline und geben Sie einen Wert für **Stepdown** an. Jede Ebene von Top bis Bottom wird in ganzen Schleifen um das Bauteil mit geraden Bewegungen geschnitten, geplant mit der eigenen Form des Fräsers, sodass in flachen Bereichen zwischen den Ebenen Stufenmarken bleiben. Eilgangbewegungen des Werkzeugs erfolgen nicht tiefer als 1 mm über der Oberkante von Modell und Rohteil; von dort fährt es im Vorschub ab- und aufwärts. Die Ebenen werden auf dem importierten Netz geplant und gegen dieses geprüft, wie beim Kugelfräser: Ein STEP-Netz mit Standardeinstellung kann bis zu 0.005 mm innerhalb der wahren Oberfläche liegen, sodass eine Werkzeugbahn, die das Netz nicht berührt, um bis zu diesen Betrag in die CAD-Geometrie hineinreichen kann. Verify prüft diese Schnitte mit dem tatsächlichen Fräser auf Konturverletzungen und misst das Rohteilmaterial, das sie stehen lassen. Stufenmarken zwischen den Ebenen erscheinen als Hinweis zur Rautiefe und blockieren den Postprozessor nicht, sodass ein fehlerfreier Waterline-Arbeitsgang vom Postprozessor ausgegeben wird. Rohteilmaterial in einer Ecke, die enger als der Fräser ist, wird gemeldet ("... mm left near move <n> where the flat or bull-nose cannot form the model") und blockiert den Postprozessor: Verwenden Sie ein Werkzeug, dessen Radius zur Ecke passt. Jedes andere Muster lehnt diese Werkzeuge ab und nennt sie in der Meldung. Auch Fill openings, rampenförmiges Eintauchen, gerade Verbindungen über Lücken (Gap link), eine vorgegebene Sehnentoleranz, Bereichseinstellungen, ausgewählte Flächen, 'Do not touch'-Elemente sowie gewählte Punkte für Start oder Werkzeugaustritt werden bei diesen Werkzeugen abgelehnt, und die Meldung nennt sie jeweils.

![Parallele 3D-Durchgänge zum Schlichten in CamCraft, die mit einem Kugelkopffräser gleichmäßig über eine kugelförmige Kuppel verlaufen](../../../images/guide/op-3d-finish-parallel.png)

Die Muster in der Reihenfolge der Pattern-Liste:

- **Waterline:** höhenkonstante Ringe nur an den Wänden.
- **Parallel**, **Parallel - multi**, **Scallop:** zuerst Linien über die flachen Bereiche (entlang einer Achse, beider Achsen oder der Diagonalen), dann übernehmen die Ringe die Wände. **Ramp** ist Parallel mit stets aktivem rampenförmigem Eintauchen.
- **Radial**, **Spiral**, **Morphed spiral:** Sehnen durch die Mitte, eine einzige nach innen laufende Spirale oder diese Kurve mit Abständen, die sich nach der darunterliegenden Neigung richten.
- **Contour**, **Project:** konzentrische Schleifen des Modellumrisses oder der auf die Oberfläche projizierte Umriss.
- **Steep and shallow:** Die Ringe bleiben den flachen Bereichen fern, und die Wände erhalten ihren eigenen Zeilenabstand (Steep stepover).
- **Blend:** Die Linien behalten die flachen Bereiche und die Ringe jede Bahn auf Flächen mit mehr als 30 Grad Neigung, sodass das Band bis 45 Grad von beiden geschnitten und die Treppenstufe an der Grenze abgetragen wird.
- **Flat:** nur die Bodenflächen.
- **Pencil**, **Corner:** entlang jeder konkaven Ecke; dabei wird entfernt, was eine dickere Referenzkugel (Pencil) oder die eigene Kugel des Arbeitsgangs (Corner) dort stehen lässt.
- **Geodesic:** Ringe, die vom offenen Rand des Modells aus entlang der Oberfläche fortschreiten. Ein geschlossener Volumenkörper hat keinen offenen Rand und wird abgelehnt.
- **Morph:** die Waterline-Ringe und zusätzlich eine Führungsbahn in der Mitte zwischen jeweils zwei Ebenen.
- **Flow:** Linien entlang der natürlichen Verlaufsrichtung der Fläche; in Bereichen ohne Verlaufsrichtung werden sie zum geraden zeilenweisen Raster.

**Häufige Ablehnungen:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (das Schlichten benötigt einen Kugelkopffräser, das angegebene Werkzeug ist ein anderer Typ); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (das Werkzeug ist ein Schaftfräser mit flacher Stirn: Das Muster Parallel schneidet mit einem Kugelkopffräser; wählen Sie das Muster Waterline und geben Sie dessen Schnitttiefe an, oder verwenden Sie einen Kugelkopffräser); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (Waterline mit flachem Schaftfräser stellt um einen vorgegebenen Betrag zu; stellen Sie die Schnitttiefe ein); "3D finish tolerance ... mm reaches the scallop ceiling" (die Toleranz beim Schlichten erreicht die Obergrenze der Rautiefe); "no surface reaches within one ball radius of the requested depths" (keine Fläche liegt innerhalb eines Kugelradius der verlangten Tiefen); "... needs ... levels (cap ...): refine the spacing or the tolerance" (zu viele Ebenen: passen Sie den Abstand oder die Toleranz an); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (zu viele Linien: vergrößern Sie den Zeilenabstand oder die Toleranz); "geodesic needs an open boundary to march from - this model is a closed shell" (Geodesic benötigt eine offene Begrenzung als Ausgangspunkt; dieses Modell ist eine geschlossene Hülle); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (das Schlichten ebener Bereiche fand innerhalb der programmierten Tiefen keine Bodenfläche, die innerhalb einer Toleranz eben ist); "pencil reference diameter ... does not exceed the op's ball" (der Referenzdurchmesser für Pencil ist nicht größer als die Kugel des Arbeitsgangs).

3D Finish verwendet einen Startpunkt und einen Punkt für den Werkzeugaustritt. Sie bestimmen die Ecke des Parallel-Rasters, an der der Schnitt beginnt und an der sein letzter Durchgang endet. Eine Auswahl, die das Raster nicht einhalten kann, wird abgelehnt, und die Meldung nennt sie. Ein Durchgang zum Schlichten, der an einer Wand endet, kann mit einem Rückzug abschließen: Die Prüfung wertet diesen Rückzug nicht mehr als Eilgang im Bauteil.

<a id="deburr"></a>

## Entgraten

<!-- catalog:examples:start -->
**Beispielfälle**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Ansicht einer Werkzeugbahn, die freiliegenden Kanten eines 3D-Modells folgt.](../../../operation-paths.svg#Deburr)

**Zweck:** das Brechen freiliegender Kanten des Modells mit einem Fasenfräser: am Rand eines offenen Modells oder an einem konvexen Knick, an dem zwei Flächen aufeinandertreffen. Der Kegel liegt auf dem Kantenbruch. Wählen Sie diesen Arbeitsgang anstelle von 2D Chamfer für einen leichten Kantenbruch an den modelleigenen Kanten in beliebiger Höhe; wählen Sie 2D Chamfer für eine Fase mit vorgegebener Breite und vorgegebenem Winkel an ausgewählten Kanten.

**Auswahl:** Kantenketten wählen nur die freiliegenden Kanten dieser Ketten aus. Bei einem ganzen Modell oder einer Auswahl ohne Kantenkette findet der Arbeitsgang Entgraten die Kanten automatisch. Ausgewählte Flächen bezeichnen das Modell; sie beschränken die Fahrt nicht auf diese Fläche. Einstellungen zur Begrenzung werden abgelehnt: Es gibt keinen Bereich, der zu begrenzen wäre. Größenangaben und Anzahl der Durchgänge befinden sich unter Geometry; eine eigene Registerkarte Passes oder Lead in / Lead out gibt es nicht.

| Registerkarte | Einstellung | Standard |
|---|---|---|
| Geometrie | Break mode (Kantenbruchmodus) | Constant width (oder Constant depth) |
| Geometrie | Break width (Brechungsbreite) | 0.5; wird im Modus Constant width angezeigt |
| Geometrie | Break depth (Kantenbruchtiefe) | 0.25; wird im Modus Constant depth angezeigt |
| Geometrie | Break profile (Kantenbruchprofil) | Chamfer, also Fase (Round, also Rundung, wird mit dem aktuellen Fasenfräser abgelehnt) |
| Geometrie | Number of passes (Anzahl der Durchgänge) | 1 (1 bis 100) |
| Geometrie | Minimum edge angle (minimaler Kantenwinkel) | 40 Grad bei einem neuen Arbeitsgang |
| Geometrie | Skip round holes (Runde Bohrungen überspringen) | aus; optional minimaler und maximaler Bohrungsdurchmesser |
| Geometrie | Unreachable edges (Unerreichbare Kanten) | Skip with note (mit Hinweis überspringen) oder Refuse (ablehnen) |
| Höhen | Window Top Z / Window Bottom Z | Modelloberseite / Modellunterseite |
| Feeds (Vorschübe) | Feed (Vorschub) / Plunge feed (Vorschub beim Eintauchen) | 1200 / 300 |

Unter **Geometry** hält **Constant width** die **Sehnenbreite** der Fase quer zur Kante konstant. **Constant depth** hält die senkrechte Tiefe von der ursprünglichen Kante bis zur Fasenfläche konstant. Keines von beiden ist ein direkter Z-Versatz der Werkzeugspitze: CamCraft ermittelt die Berührpunkte des Kegels mit beiden angrenzenden Flächen. Ein offener Rand verwendet eine orthogonale virtuelle zweite Fläche. Eine Fläche ohne gültigen Kegelkontakt wird abgelehnt, statt ihr einen angenäherten Schnitt zuzuweisen.

Beispielsweise hat eine Sehne von 0.5 mm an einer 90-Grad-Kante eine senkrechte Kantenbruchtiefe von 0.25 mm. Setzen Sie **Number of passes** auf 2, um diesen Kantenbruch in zwei gleich großen Schritten zu erreichen, von flach bis zur vollen Größe. Jeder Durchgang führt einen Rückzug auf die Sicherheitshöhe aus, bevor erneut eingetaucht wird. **Constant width** überspringt Keile, die spitzer als 30 Grad sind; **Constant depth** überspringt Keile, die stumpfer als 150 Grad sind. Die Hinweise zur Werkzeugbahn melden diese übersprungenen Kanten.

Die Ebenen **Window Top Z / Window Bottom Z** begrenzen die Werkzeugspitze, nicht die Kante selbst. Eine Kante, die außerhalb des Fensters verläuft, wird entlang ihrer eigenen Linie gekappt. Jeder Durchgang muss hineinpassen: "a pass leaves the tip window" bedeutet, dass Sie das Fenster vergrößern oder weniger Durchgänge verwenden müssen. **Round** (Rundung) ist mit einem spitzkegeligen Fasenfräser weiterhin nicht verfügbar: "a Round break profile needs a ball-tipped cutter" (das Kantenbruchprofil Round benötigt einen Fräser mit Kugelspitze); wählen Sie **Chamfer**.

**Inkompatible Änderung am Dateiformat:** Die Projektformatversion 76 speichert die neuen Größenangaben für den Kantenbruch. Beim Laden eines Arbeitsgangs Entgraten aus Version 75 oder früher wird dessen alte Breite mit sqrt(2) multipliziert, wodurch das alte Rücksetzmaß an einer 90-Grad-Kante in die Sehnenbreite umgerechnet wird, und es wird ein Durchgang mit Constant width und Chamfer (Fase) ausgewählt. Beispielsweise wird aus einer alten Breite von 0.5 mm etwa 0.7071 mm. Ältere Builds können das neuere Projektformat nicht lesen; behalten Sie bei Bedarf eine ältere Kopie und generieren Sie den Arbeitsgang Entgraten neu, um vor der Ausgabe mit dem Postprozessor seine tatsächlichen Kontakte mit den Flächen zu prüfen.

Unter Geometry fügt **Exclude the picked edges** ausgewählte Kantenketten der Ausschlussliste hinzu. Ausgeschlossene Kanten bleiben scharf, auch wenn sie zugleich zum Schneiden ausgewählt sind. Eine fehlende ausgeschlossene Kette wird abgelehnt, und die Meldung nennt sie.

Der minimale Kantenwinkel entfernt flache konvexe Knicke aus dem automatisch ermittelten Kantensatz. Der Bohrungsfilter lässt erkannte Ränder runder Bohrungen innerhalb des angegebenen Durchmesserbereichs aus. Diese beiden Filter entfernen keine ausdrücklich ausgewählte Kante. Jede übersprungene Gruppe erzeugt einen Hinweis zur Werkzeugbahn. Ältere Dateien ohne minimalen Winkel behalten null Grad, sodass ihr automatisch ermittelter Kantensatz unverändert bleibt. Eine gespeicherte Auswahl von Kantenketten schneidet jetzt nur diese Kanten und muss einmal neu generiert werden.

**Unreachable edges** legt fest, was mit Kanten geschieht, die steiler sind, als der Kegel erreichen kann. **Skip with note** lässt sie aus und meldet die Anzahl der übersprungenen Kanten. **Refuse** bricht die Generierung ab, nennt die Anzahl und hinterlässt keine Werkzeugbahn. Kanten außerhalb des Höhenfensters zählen nicht. Lesen Sie die Hinweise, bevor Sie den Postprozessor ausführen.

**Häufige Ablehnungen:** "Deburr rides its cone over the edge - it needs a chamfer mill" (Entgraten führt den Kegel über die Kante und benötigt einen Fasenfräser); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (der Kantenbruch reicht weiter an der Flanke des Kegels hinauf; die Angaben nennen dieses Maß und die Schneidenlänge des Werkzeugs); "deburr found no exposed edge inside the programmed window" (Entgraten fand keine freiliegende Kante innerhalb des programmierten Fensters); "deburr clearance plane below the window top - the plunge would start inside the cut" (die Sicherheitsebene liegt unter der Oberkante des Fensters; das Eintauchen würde innerhalb des Schnitts beginnen).

Entgraten verwendet einen Startpunkt und einen Punkt für den Werkzeugaustritt. Die Kette, die dem Startpunkt am nächsten liegt, wird zuerst geschnitten, beginnend an ihrem nächstgelegenen Ende. Die Kette, die dem Punkt für den Werkzeugaustritt am nächsten liegt, wird zuletzt geschnitten. Eine unmögliche Auswahl wird abgelehnt, und die Meldung nennt sie. Dazu gehört auch, dass Startpunkt und Punkt für den Werkzeugaustritt auf derselben Kette liegen, während noch andere Ketten übrig sind.

## Bei einem Modell mit verringerter Genauigkeit

Ein STEP-Modell, das gröber importiert wurde, als der Importer zusichert, wird als Modell mit reduzierter Genauigkeit gekennzeichnet. 3D Pocket (Tasche) und 3D Finish (Schlichten) werden weiterhin dagegen geprüft, wobei ihre Toleranzen um das Maß verschärft werden, um das es gröber ist: strenger, niemals lockerer. Wenn der Überschuss eine ganze Toleranz aufbraucht (bei 3D Finish dessen eigene Rautiefe, Cusp height), verweigert der Postprozessor den Arbeitsgang: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget". Die Prüfungen von Deburr (Entgraten) werten den Überschuss noch nicht aus, daher wird es bei jedem Modell mit reduzierter Genauigkeit abgelehnt: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget".

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
