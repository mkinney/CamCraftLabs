> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Einen Hersteller-STEP einer Spannvorrichtung oder eines Maschinenschraubstocks verwenden

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Hersteller von Aufspannplatten, Zwischenplatten und modularen Maschinenschraubstöcken veröffentlichen STEP-Modelle ihrer Hardware. Diese Seite zeigt, wie Sie eines in CamCraft als Spannvorrichtung einbringen, in die richtige Ausrichtung drehen, an der Maschine platzieren und in der Spannvorrichtungsbibliothek speichern. Die Beschriftungen unten entsprechen den Bezeichnungen in der App.

## 1. Das Modell öffnen: Einheiten und Maßstab

1. Wählen Sie **File > Model** (Ctrl+O) und wählen Sie die Datei `.step` (oder `.stp`).
2. Eine STEP-Datei, die Zoll deklariert, wird in Zoll gelesen und in Millimetern angezeigt. Prüfen Sie eine bekannte Bemaßung anhand der Zeichnung des Herstellers (zum Beispiel die Gesamtlänge einer Platte). Weicht sie um das 25.4-Fache ab, entspricht die Einheit der Datei nicht dem, was die Zeichnung sagt; fragen Sie den Hersteller nach einem metrischen oder korrigierten Modell, bevor Sie fortfahren.
3. Die Seite **Post** der Aufspannung hat eine Auswahl **Program units**: **Millimeters** oder **Inches**. Sie ändert, wie Zahlen angezeigt und eingegeben werden, und die Einheit des ausgegebenen Programms. Das Modell selbst wird immer in Millimetern gespeichert.
4. Eine STEP-Baugruppe, die ein Bauteil über ihre Vorkommen verschiebt, dreht oder wiederholt, wird abgelehnt, und die Meldung nennt den Körper. CamCraft wendet Baugruppenplatzierungen noch nicht an (#6707). Vor #6707 kam ein solches Bauteil an der falschen Stelle oder nur als eine Kopie herein. Bitten Sie den Hersteller um das Modell als ein Bauteil, oder exportieren Sie es aus einem CAD-Programm als ein Bauteil ohne die Baugruppenstruktur.

## 2. Es so ausrichten, dass es auf dem Maschinentisch steht

Das Modell muss mit der Montagefläche nach unten auf dem Maschinentisch liegen.

1. Wählen Sie das importierte Modell im Browserbaum, um seine Seite **Model** zu öffnen. Die Schaltflächen **Turn X+ / X- / Y+ / Y- / Z+ / Z-** drehen das Modell um eine Vierteldrehung um die Weltachsen und wirken sofort.
2. Geben Sie für jeden anderen Winkel **Tilt about X (roll)**, **Tilt about Y (pitch)** und **Turn about Z (yaw)** in Grad ein (und **X**, **Y**, **Z**, um es zu verschieben) und drücken Sie dann **Apply**. Jede Änderung ist ein Undo-Schritt. (Die Dreh- und **Align WCS (3-2-1)**-Bedienelemente auf **Setup > Origin** bewegen das Werkstückkoordinatensystem der Aufspannung, nicht das Modell. Verwenden Sie sie nicht, um eine Spannvorrichtung aufzurichten.)
3. Sehen Sie sich das Modell von oben an, bevor Sie fortfahren: Das Bauteil sollte so stehen, wie es an der Maschine liegen wird.

## 3. Als Spannvorrichtung markieren

1. Öffnen Sie im Browserbaum das Menü des Modells und wählen Sie **Use as fixture** (oder **Stop using as fixture**, um es rückgängig zu machen).
2. Eine Spannvorrichtung wird auf Kollisionen mit den Werkzeugbahnen geprüft. Sie wird nicht bearbeitet: CamCraft lehnt einen Arbeitsgang ab, dessen Quelle eine Spannvorrichtung ist.
3. Um eine Spannvorrichtung direkt aus einer Datei hinzuzufügen, öffnen Sie den Knoten **Fixtures** der Aufspannung und wählen Sie **Import fixture…**.

## 4. An der Maschine platzieren

1. Öffnen Sie **Setup > Setups**, suchen Sie die Spannvorrichtung im Abschnitt **Fixtures** und wählen Sie in ihrer Zeile **Locate part…**.
2. Wählen Sie ein bis drei Verknüpfungen: eine Fläche oder einen Eckpunkt des Bauteils, dann die Fläche oder den Eckpunkt der Spannvorrichtung, auf der es sitzt. Typische Verknüpfungen sind eine Bodenfläche, eine feste Backe und ein Anschlag (drei Punkte, 3-2-1).
3. Legen Sie bei Bedarf einen Versatz in Millimetern oder eine Drehung in Grad fest und wählen Sie dann **Apply locate**. CamCraft lehnt eine Platzierung ab, die das Bauteil in die Spannvorrichtung setzt, und nennt den Grund.
4. Dieselbe Platzierung kann in der Zeile **Locate in fixture** des Bauteils auf der Modellseite gestartet werden.

## 5. In der Bibliothek speichern und wiederverwenden

1. Wählen Sie am Knoten **Fixtures** der Aufspannung **Save fixture to library…**. CamCraft fragt nach, bevor es einen Eintrag mit demselben Namen ersetzt.
2. Öffnen Sie in einer anderen Aufspannung oder einem anderen Dokument den Knoten **Fixtures**, wählen Sie **Insert from library…** und wählen Sie dann den Eintrag.

## 6. Grenzen, die Sie kennen sollten

- **Feste Backenöffnung.** Das Maschinenschraubstockmodell eines Herstellers hat eine Backenöffnung. Modellieren Sie es mit der Öffnung, die Sie verwenden werden, oder verwenden Sie die eingebauten parametrischen Maschinenschraubstöcke (ausgeliefert in PR #802, #788).
- **Lochraster der Aufspannplatte.** Eingebaute Aufspannplatten platzieren Spannvorrichtungen in einem Schritt auf einem Lochraster (ausgeliefert in PR #823, #819). Verwenden Sie **Locate part…**, um eine Spannvorrichtung zu platzieren, die nicht auf einem Plattenraster liegt.
- **Sicherheitsabstände prüfen.** Das Modell ist nur so genau wie die Datei des Herstellers. Prüfen Sie den Sicherheitsabstand an der echten Hardware vor einem ersten Schnitt.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28de%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=de&commit=485ba2026fa8702e87091060be95f53cab10e857) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28de%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=de&commit=485ba2026fa8702e87091060be95f53cab10e857).
