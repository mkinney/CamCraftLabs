+++
title = "Spannmittel und Vorrichtungen"
description = "Maschinenschraubstöcke, Platten, Zubehör, Spannfutter und importierte Vorrichtungen sowie das, was die Prüfungen damit tun."
weight = 2
aliases = ["guide/workholding/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Eine Vorrichtung ist Stahl, den die Maschine nicht treffen darf. CamCraft berücksichtigt sie in den Kollisionsprüfungen: Die Freigabeprüfung des Postprozessors liest die Vorrichtungen live, sodass ein Werkzeug oder Werkzeughalter, das bzw. der gegen eine Backe eines Maschinenschraubstocks oder eine Spannpratze stoßen würde, unter Nennung des Namens abgelehnt wird, bevor der Postprozessor etwas ausgibt. Erst das Modellieren der Spannmittel macht eine Simulation vertrauenswürdig. Eine Vorrichtung wird nie bearbeitet; ein Arbeitsgang, dessen Quelle eine Vorrichtung ist, wird abgelehnt.

Alles Folgende wird am Knoten {{ <icon name="tree-fixture" /> }} **Fixtures** der Aufspannung im Browser hinzugefügt (jede Aufspannung hat ihre eigenen), und jede Platzierung oder Bearbeitung ist ein einziger Rückgängig-Schritt. Zu jeder Aktion gibt es auch ein MCP-Werkzeug, das bei der jeweiligen Art genannt ist.

## Integrierte Maschinenschraubstöcke

**Add built-in vise…** öffnet einen Dialog mit einer Größenliste (Backenbreite) und einer Liste **5-axis self-centering**. Ein Standard-Maschinenschraubstock hat eine feste und eine bewegliche Backe; ein selbstzentrierender Maschinenschraubstock schließt beide Spannbacken zu seiner Mitte hin, sodass das Rohteil zentriert sitzt. **Place** setzt ihn auf die Maschine, an das Rohteil der Aufspannung angepasst: Der Dialog zeigt vor dem Platzieren, wo der Maschinenschraubstock zu liegen kommt und wie weit sich die Spannbacken öffnen, oder meldet, dass die Aufspannung noch kein Rohteil hat (er bietet **Open the Stock page** an). Wenn **Fit to the stock** aktiviert ist, akzeptiert **Turn about Z (yaw)** Vierteldrehungen (`0`, `90`, `180` oder `270` Grad), sodass die Spannbacken in Y- oder X-Richtung spannen; ist das Rohteil bei der aktuellen Drehung zu breit und würde eine Drehung um 90 Grad passen, nennt die Ablehnung diese Drehung.

In der Zeile des Maschinenschraubstocks bearbeitet **Jaw opening** mit **Set opening** die Öffnung, und **Open to stock** schließt die bewegliche Backe bis an das Rohteil. MCP: `add_builtin_vise` (mit optionalem `turn_deg`, wenn `fit_to_stock` auf true gesetzt ist), `set_vise`.

## Zubehör

**Add accessory…** fügt Parallelstücke, einen 1-2-3-Block, einen Stufenblock, ein Spanneisen oder eine weiche Backe hinzu, jeweils aus wenigen Maßen erzeugt, die Sie später bearbeiten können. MCP: `add_accessory`, `set_accessory`.

Eine weiche Spannbacke kann von einer von neun Standardvorgaben ausgehen: 4 in Spannbacken mit 4 x 2 x 1 und 4 x 1.5 x 1, eine 5 in Spannbacke mit 5.2 x 2 x 1, 6 in Spannbacken mit 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 und 6 x 2.5 x 1 sowie 8 in Spannbacken mit 8 x 3 x 1 und 8 x 3 x 1.5 (Länge x Höhe x Dicke, in Zoll). Die Liste ist eine Arbeitserleichterung, kein Herstellerkatalog. Eine Spannbacke speichert außerdem den Mittenabstand ihrer Schrauben, ihre Schraube (reiner Text mit höchstens 40 Zeichen) und ihr Material, `aluminum` oder `steel`. Der Mittenabstand der Schrauben muss positiv und kleiner als die Breite der Spannbacke sein. Das Material wird noch nirgends ausgewertet. Über MCP nimmt `add_accessory` den Parameter `preset` an; `add_accessory` und `set_accessory` nehmen `bolt_centres`, `screw` und `material` an. Ältere Projekte werden unverändert geladen.

![Integrierter Sechs-Zoll-Maschinenschraubstock, der das Rohteil auf Parallelstücken hält, mit Werkzeugbahnen für Planfräsen und Kontur, die an den Spannbacken frei vorbeiführen](../../../images/guide/workholding-vise-toolpath.png)

Derselbe Dialog fügt ein Drehfutter hinzu: ein 3-Backen-Futter, ein 4-Backen-Futter oder ein Spannzangenfutter. Ist **Fit to the stock** aktiviert, spannt das Futter das runde Rohteil der Aufspannung, mit seiner Stirnfläche an der Unterseite des Rohteils; das Kästchen ist beim Öffnen aktiviert, wenn das Rohteil rund ist. Ein Backenfutter bietet zwei weitere Einstellungen:

- **Grip**: **Outside** (die Spannbacken schließen am Werkstück) oder **Inside (in a bore)** (die Spannbacken öffnen sich in die Bohrung des Werkstücks; der Spanndurchmesser ist diese Bohrung, und die Spannbacken verlaufen von dort nach innen). Eine Innenspannung wird über die Position platziert, weil das Rohteil seine Bohrung nicht angibt.
- **Step height** und **Step depth**: gestufte Spannbacken. Das Werkstück sitzt auf der Stufe, sodass die Stirnfläche eines angepassten Futters um die Stufenhöhe unter dem Rohteil liegt. Lassen Sie beide für glatte Spannbacken auf 0.

## Aufspannplatten und modulare Maschinenschraubstöcke

**Add fixture plate…** fügt eine Rasterplatte (Aufspannplatte) hinzu: Größe, Lochteilung, Versatz der ersten Bohrung und Gewinde. Positionen im Raster werden wie eine Zelle in einer Tabellenkalkulation benannt. Die Zeile einer Platte bietet **Add mod vise pair…**: einen festen Backenblock und einen verstellbaren, an ausgewählten Rasterbohrungen verschraubt, mit **Place pair**. **Edit jaw block…** hat **Set figures** und **Re-fit to stock**. Bei einer importierten Platte kann das Raster erkannt werden. Integrierte Platten werden als Volumenkörper gezeichnet (Bohrungen gefüllt), was für die Prüfungen die sichere Seite ist. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Importierte Spannvorrichtungen und die Bibliothek

**Import fixture…** liest eine Netz- oder STEP-Datei als Spannvorrichtung ein. Die Schritte für ein Herstellermodell (Prüfung der Einheiten, Ausrichtung, Platzierung) stehen auf der [Seite zu Spannvorrichtungen von Herstellern](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** bewahrt eine Spannvorrichtung auf (vor dem Ersetzen eines gleichnamigen Eintrags wird nachgefragt), und **Insert from library…** platziert eine gespeicherte in einer anderen Aufspannung oder einem anderen Dokument. MCP: `add_fixture`.

Die Bibliotheksfenster zeigen oben die Bibliotheksdatei und haben ihre Schaltflächen in einer festen Fußzeile. **Save fixture to library** hat ein Kontrollkästchen für jede Spannvorrichtung der Aufspannung, eine Auswahl **Placed by** (**Model origin** oder **Bottom centre**) und eine optionale **Note**. **Insert from library** listet die gespeicherten Spannvorrichtungen mit ihrer Facettenanzahl und Notiz auf und nimmt den Bezugspunkt (X, Y, Z und drei Drehungen) entgegen, an den die Spannvorrichtung in der Aufspannung kommt. Die Rückfragen **Replace in the library** und **Delete from the library** öffnen sich über dem Fenster: Ein Löschen ändert die Bibliotheksdatei und kann nicht rückgängig gemacht werden. Enter beantwortet keine der beiden Rückfragen; klicken Sie auf **Replace** oder **Delete**. Cancel oder Escape lässt das Fenster offen und verwirft nur die Rückfrage.

Platzieren Sie eine Spannvorrichtung in ihrer Zeile mit **Place…** (X, Y, Z und Gierwinkel) oder **Locate part…**, das eine Fläche oder einen Eckpunkt des Bauteils mit einer Fläche oder einem Eckpunkt der Spannvorrichtung verknüpft (eine bis drei Verknüpfungen, etwa eine Bodenfläche, eine Backe und ein Anschlag). Eine Platzierung, durch die das Bauteil oder das Rohteil in der Spannvorrichtung liegt, erzeugt eine Warnung, die beide und einen Punkt nahe der Überlappung nennt. Es ist eine Warnung, keine Ablehnung, weil ein Maschinenschraubstock oft auf ein Bauteil mit Nennmaß geschlossen gezeichnet wird.

## Spannmittel für die Drehbearbeitung

Ein Futter ist ein integriertes Zubehörteil (siehe oben) oder eine importierte Spannvorrichtung oder eine aus der Bibliothek. Lassen Sie **Fixed (does not turn with the part)** bei einem Futter deaktiviert, denn es dreht sich mit dem Bauteil. Aktivieren Sie die Option für einen Reitstock oder einen Maschinentisch: Er steht still, während ein Rundtisch das Bauteil dreht, und wird im Maschinenbezugssystem geprüft.

Eine Aufspannung zum Drehen oder für die Komplettbearbeitung (angetriebene Werkzeuge) hat auf der Seite Setups außerdem **Workholding max rpm** (**Apply rpm** / **Clear rpm**), die zulässige Höchstdrehzahl des Futters oder der Spannzange. Dieser Spannmittel-Höchstwert wird so eingehalten:

- Die konstante Schnittgeschwindigkeit (G96) wird auf den niedrigsten der Höchstwerte von Maschine, Werkzeug und Spannmittel begrenzt.
- Ein Arbeitsgang mit konstanter Drehzahl (G97) über diesem Wert wird vom Postprozessor abgelehnt und nie stillschweigend gekappt: Der Schnitt wurde mit dieser Drehzahl geplant, die Korrektur liegt also bei Ihnen.
- Das Drehen des Werkstücks in der C-Achse (angetriebene Werkzeuge) wird anhand der C-Drehrate der Maschine gegen den Grenzwert beurteilt.

MCP: `set_workholding_max_rpm`.

Auch der Körper eines Drehwerkzeughalters wird gegen die Spannmittel der Aufspannung geprüft: Futter-Spannbacken, die sich mit dem Bauteil drehen, und stillstehender Stahl, etwa ein Reitstock oder eine Lünette. Wenn eine 4. Achse, die das Werkstück um X dreht, teilt, prüft der Postprozessor, ob das sich drehende Werkstück an der Fläche, an der der Rundtisch verschraubt ist, und an den feststehenden Spannvorrichtungen entlang dieser Fläche frei vorbeigeht. Bei einem Anstoßen lehnt der Postprozessor ab und nennt das Getroffene beim Namen, und stillstehender Stahl, den die Schwenkprüfung nicht lesen kann, wird ausdrücklich als nicht beurteilt genannt.

## Router und Plasma

CamCraft hat kein Modell für einen Vakuum-Maschinentisch oder Lamellenrost. Für ein ebenes Blech auf einem Router gibt der [Blechauftrag](@/guide/check-and-post/machines.md) das Blech an, wo der Z-Nullpunkt liegt (Blechoberseite oder Opferplatte), die Tiefenzugabe, um die beim Durchschneiden in die Opferplatte geschnitten wird, und den Sicherheitsabstand zu den Spannpratzen. Spannvorrichtungen sind Stahl, dem auszuweichen ist. Eine Schraube oder eine Spannpratze kann also als importierte Spannvorrichtung oder als Zubehör-Spannvorrichtung modelliert werden, und nichts hält das Blech für Sie.

## Wenn sich das Rohteil ändert

Eine Spannvorrichtung wird nur einmal an das Rohteil angepasst. Sie bewegt sich nicht, wenn Sie später die Größe oder die Lage des Rohteils ändern. Wenn dann ein Maschinenschraubstock, Parallelstücke, eine Platte, ein Block oder ein Spannfutter Abstand zum Rohteil hat oder darin steht, sagt die Karte Issues, welches Element und um wie viel, und der Postprozessor wird gesperrt. Drücken Sie **Seat on the stock**, oder **Part hangs here**, wenn nichts das Bauteil trägt und die Spannbacken es halten. Wenn das Rohteil ganz aus dem einzigen Maschinenschraubstock heraus oder vom einzigen Block herunter verschoben wurde, gibt die Zeile den Abstand an: Passen Sie die Spannvorrichtung erneut an das Rohteil an, oder verschieben Sie sie dorthin. Ein Spannfutter, das sich nicht um das neue Rohteil schließen kann, etwa bei einem rechteckigen Block, sperrt den Postprozessor ebenfalls: Verwenden Sie ein passendes Spannfutter oder Rohteil, oder zeigen Sie die realen Spannbacken mit einer importierten Spannvorrichtung. Die Auflage einer importierten oder gezeichneten Spannvorrichtung wird hier nicht geprüft: Prüfen Sie sie selbst.

## Spannvorrichtungen, die aufeinander stehen

An der Maschine steht ein Block oder ein Maschinenschraubstock auf dem, was darunter liegt. Wenn das Modell eine Lücke zwischen einer Spannvorrichtung unter dem Bauteil und der Spannvorrichtung darunter zeigt, liegt die untere an der Maschine höher als im Modell, und ein Schnitt könnte sie erreichen. Dann wird der Postprozessor gesperrt: "is modelled 2.000 mm over fixture ... and stands on nothing" (ist über einer Spannvorrichtung modelliert und steht auf nichts). **Issues** zeigt dieselbe Zeile. Korrigieren Sie die Höhen mit **Place…**. Wenn die Lücke auch an der Maschine vorhanden ist, drücken Sie **Gap is right**. Diese Antwort gilt nur für diesen Abstand: Eine andere Lücke fragt erneut. Wenn ein Netz zu viele Flächen zum Lesen hat, nennt die Meldung jede Spannvorrichtung, die nicht beurteilt wurde: Vergleichen Sie diese Höhen mit der Maschine, bevor Sie bestätigen. Die unterste Spannvorrichtung steht auf dem Maschinentisch und braucht keine Antwort. Ein Stift, eine Schraube oder eine Mutter, die nur in der Platte hängt, trägt nichts: Die Meldung sagt dann, dass die Spannvorrichtung "rests only on" (liegt nur auf) diesem Element, "which is not shown to stand" (von dem nicht gezeigt ist, dass es steht). Nur ein ebener, waagerechter Kontakt zählt. Ein Rundstab, ein Prisma oder ein Keil "touches ... on a line or a slope only" (berührt nur an einer Linie oder einer Schräge) oder zeigt einen Abstand, auch wenn seine Höhe richtig ist: Vergleichen Sie ihn mit der Maschine und drücken Sie **Gap is right**. Eine Spannpratze mit Luft darunter wird nicht beurteilt. MCP: `confirm_fixture_gap`.

## Zweite Aufspannungen

**New setup** mit aktiviertem **Carry stock and WCS over** kopiert das Rohteil und den Werkstücknullpunkt; platzieren Sie die Kopie neu, um das Umspannen zu beschreiben. Eine Aufspannung, deren Rohteilquelle das ist, was die frühere Aufspannung übrig gelassen hat, prüft ihre Spannvorrichtungen gegen diesen übernommenen Körper. Eine Backe des Maschinenschraubstocks oder eine Spannpratze, die in Material sitzt, das die frühere Aufspannung stehen gelassen hat, wird abgelehnt: Die Spannvorrichtung der Aufspannung "stands inside the stock carried from" (steht in dem Rohteil, das übernommen wurde aus) der früheren Aufspannung; verschieben Sie also die Spannvorrichtung oder prüfen Sie die Spannung erneut.

**Fit to the stock**, **Open to stock** und die Anpassungen von Parallelstücken, Spannfutter und Mod-Schraubstock verwenden diesen übernommenen Körper ebenfalls. Wenn die erste Aufspannung die Oberseite plan gefräst hat und die zweite das Bauteil umdreht, steht der Maschinenschraubstock unter der gefrästen Seite, und die Spannbacken schließen sich um das, was dazwischen steht. Ist ein Arbeitsgang der früheren Aufspannung veraltet, wird die Anpassung abgelehnt, und die Meldung nennt ihn beim Namen: Generieren Sie ihn zuerst, oder platzieren Sie den Maschinenschraubstock über die Position.

Ein integrierter Maschinenschraubstock in einer solchen Aufspannung muss an diesem Rohteil stehen. Das Bauteil muss auf der Bodenfläche des Schraubstocks liegen oder auf Parallelstücken, die auf der Bodenfläche stehen, und beide Spannbacken müssen es berühren. Wenn nicht, sagt die Karte Issues, was falsch ist und um wie viel, die Prüfung der Spannvorrichtung (Fixture) wird nicht bestanden, und der Postprozessor wird gesperrt. Es gibt zwei Antworten:

- **Seat on the stock** verschiebt den Maschinenschraubstock mit seinen Parallelstücken und schließt die Spannbacken, in einem Rückgängig-Schritt. Nichts bewegt sich, bevor Sie darauf drücken.
- **Part hangs here** sagt, dass nichts das Bauteil trägt und die Spannbacken es in dieser Höhe halten, zum Beispiel weil Sie die Parallelstücke herausgenommen haben. Es betrifft nur die Höhe. Wenn sich das Rohteil, die Spannbacken, die Parallelstücke oder der Maschinenschraubstock ändern, fragt CamCraft erneut.

Ein Bauteil, das ohne Maschinenschraubstock auf einer Platte, einem Block oder Parallelstücken liegt, muss eines davon berühren. Eine Spannpratze oder ein Anschlag auf der Platte ändert daran nichts. Die Bodenfläche des Nests einer weichen Backe zählt ebenfalls. CamCraft prüft noch nicht, worauf die Spannvorrichtungen stehen: Wenn ein Maschinenschraubstock oder ein Block mit einer Lücke über einer Platte steht, fordert der Postprozessor Sie auf, diese Höhen zu prüfen.

Wenn die frühere Aufspannung das Bauteil aus seinem Rahmen freigeschnitten hat, wird nur das Stück mit dem Bauteil gehalten. Der Rahmen ist noch im Rohteil der Aufspannung: Geben Sie der Aufspannung ein eigenes Rohteil, um dort zu spannen, wo der Rahmen stand. Die Auflage eines importierten Maschinenschraubstocks wird nicht geprüft, und der Postprozessor sagt das. Vergleichen Sie das Modell mit der Maschine und drücken Sie **I checked the seat**: Die Zeile verschwindet, bis sich das Rohteil, ein Bauteil oder eine Spannvorrichtung ändert. Für einen liegenden Rundstab, der in einer früheren Aufspannung geschnitten wurde, gilt dieselbe Antwort, weil seine runden Seiten nur auf etwa einen halben Millimeter genau bekannt sind. Bei einer größeren Abweichung wird der Postprozessor gesperrt, und die Meldung gibt den Abstand an. MCP: `seat_fixture`.

Weiche Backen für Arbeitsgang 2 sind ein Zubehör in der zweiten Aufspannung. Siehe [Aufspannungen](@/guide/set-up/setups.md).

## Häufige Ablehnungen

| Ihre Aktion | Anzeige | Abhilfe |
|---|---|---|
| Ein Werkzeug oder Werkzeughalter erreicht eine Spannvorrichtung | die Problemzeile `<operation>: <hit>` der Postprozessor-Sperre, die die Bewegung und den getroffenen Stahl nennt | Spannvorrichtung verschieben oder Werkzeugbahn oder Werkzeug ändern |
| Eine Spannvorrichtung kann nicht beurteilt werden (ein offenes Netz) | die Spannvorrichtung wird anhand ihres Hüllquaders beurteilt, was im Zweifel eher einen Treffer ergibt | das Netz reparieren oder den Hüllquader akzeptieren |
| Eine Spannvorrichtung im Bauteil oder Rohteil platziert | Warnung: Das Bauteil "would sit inside the fixture" (würde in der Spannvorrichtung sitzen), oder das Rohteil "would sink into the fixture" (würde in die Spannvorrichtung eindringen) | neu platzieren oder neu verknüpfen |
| Ausgabe mit einer Spannvorrichtung, die im Bauteil oder im noch unbearbeiteten Rohteil gezeichnet ist | Spannvorrichtung "is drawn inside" (ist innerhalb gezeichnet) des Bauteils oder des Rohteils, mit einem Punkt | setzen Sie die Spannvorrichtung dorthin, wo sie an der Maschine steht, oder korrigieren Sie ihre Größe, das Modell oder das Rohteil |
| Spannvorrichtung einer späteren Aufspannung, gezeichnet in Rohteil, das eine frühere Aufspannung geschnitten haben kann | "not checked for steel inside the work" (nicht auf Stahl innerhalb des Werkstücks geprüft), mit der Spannvorrichtung und dem Rohteil | stellen Sie sicher, dass die Spannvorrichtung dort steht, wo das Rohteil durch einen Schnitt entfernt ist |
| Futterbacke im Rohteil einer übernommenen Aufspannung | Spannvorrichtung "stands inside the stock carried from" (steht in dem Rohteil, das übernommen wurde aus) der früheren Aufspannung | die Spannvorrichtung verschieben |
| Eine Spannvorrichtung ist über einer Lücke modelliert | Spannvorrichtung "is modelled N mm over fixture ... and stands on nothing" (ist über einer Spannvorrichtung modelliert und steht auf nichts) | korrigieren Sie die Höhen, oder drücken Sie **Gap is right** in Issues |
| Maschinenschraubstock angepasst, bevor die frühere Aufspannung die Auflageseite des Rohteils plan gefräst hat | "the stock that 'NAME' leaves starts N mm over its floor" (das Rohteil, das die frühere Aufspannung hinterlässt, beginnt über der Bodenfläche des Maschinenschraubstocks) | **Seat on the stock** in seiner Zeile unter Issues |
| Das Rohteil wurde geändert, nachdem Sie den Maschinenschraubstock angepasst haben | "the stock starts N mm over the parallels" (das Rohteil beginnt über den Parallelstücken) oder "a jaw stands N mm off the stock" (eine Spannbacke steht vom Rohteil ab) | **Seat on the stock** in seiner Zeile unter Issues |
| Anpassung in einer Aufspannung, deren frühere Arbeitsgänge veraltet sind | das Rohteil, das die frühere Aufspannung hinterlässt, "is not known" (ist nicht bekannt) | generieren Sie diesen Arbeitsgang und passen Sie dann erneut an |
| G97 über der zulässigen Höchstdrehzahl des Futters | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (dreht das Werkstück über dem Spannmittel-Höchstwert der Aufspannung) | die Drehzahl des Werkzeugs senken oder die tatsächliche zulässige Höchstdrehzahl des Futters angeben |
| Drehen in der C-Achse über dem zulässigen Wert, oder keine C-Drehrate angegeben | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (dreht das Werkstück in der C-Achse über dem Spannmittel-Höchstwert der Aufspannung) oder "the machine states no C rate" (die Maschine gibt keine C-Drehrate an) | die tatsächliche zulässige Höchstdrehzahl des Futters oder die C-Drehrate der Maschine angeben |
| Die Öffnung einer importierten Spannvorrichtung bearbeitet | "is not a built-in vise (an imported fixture has a fixed shape)" (ist kein integrierter Maschinenschraubstock; eine importierte Spannvorrichtung hat eine feste Form) | die Öffnung modellieren, die Sie verwenden werden, oder einen integrierten Maschinenschraubstock verwenden |
| Ein Grenzwert unter 1 rpm oder über der Obergrenze | "a workholding maximum must be at least 1 rpm" (Mindestwert für den Spannmittel-Höchstwert) | einen realen zulässigen Wert eingeben |

## Nicht enthalten

Für das Bearbeiten weicher Backen und für Reitstockspitzen gibt es in CamCraft kein eigenes Modell. Eine Auskraglänge, die kürzer als die Tiefe eines Maschinenschraubstocks ist, zeigt sich nur dadurch, dass der Werkzeughalter oder das Werkzeug an die Backe stößt, nicht durch eine eigene Meldung.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
