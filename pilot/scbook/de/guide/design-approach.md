> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://docs.solidcraft.io/guide/design-approach.html>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://docs.solidcraft.io/guide/design-approach.html>.

> Inoffizielle, maschinell übersetzte PILOT-Fassung des SolidCraft-Handbuchs, nur zur Evaluierung. Nicht von einem Muttersprachler geprüft; nicht von SolidCraft befürwortet. Das englische Original ist maßgebend: <https://docs.solidcraft.io/guide/design-approach.html>.

# Wie ein Design aufgebaut wird

SolidCraft ist ein parametrischer, verlaufsbasierter Modellierer. Sie formen die Geometrie nicht direkt: Sie beschreiben die Schritte, die sie erzeugen, und SolidCraft berechnet das Ergebnis aus diesen Schritten. Ändern Sie einen Schritt oder einen Wert, und alles danach wird neu berechnet. Diese Seite erklärt diese Idee und die üblichen Arbeitsweisen damit. Die folgenden Seiten behandeln jedes Werkzeug im Einzelnen; das [Glossar](../reference/glossary.md) definiert die meisten der hier verwendeten Begriffe.

## Die Idee in einem Absatz

Ein **Design** enthält eine **Zeitleiste**: eine geordnete Liste von **Features**. Die meisten Bauteile beginnen mit einer **Skizze**, einer 2D-Zeichnung auf einer Ebene, die durch **Abhängigkeiten** und **Bemaßungen** in Form gehalten wird. Ein Feature wie Extrudieren oder Rotieren macht aus den geschlossenen Bereichen der Skizze einen **Volumenkörper**; spätere Features fügen ihm etwas hinzu, führen Schnitte in ihm aus oder vollenden ihn (Bohrungen, Verrundungen, Aushöhlen). Jede Bemaßung und jede Feature-Eingabe ist ein **Parameter**, sodass eine Größe jederzeit geändert werden kann und die Zeitleiste ab dem ersten Feature neu aufgebaut wird, das sie verwendet.

```text
sketch (plane + constraints + dimensions)
   └─ feature (extrude, revolve, …)  →  body
         └─ more features (holes, fillets, patterns, shell, …)
               └─ change a parameter  →  the timeline rebuilds
```

## Prinzipien, die ein Design leicht änderbar machen

- **Erfassen Sie die Absicht, nicht nur die Form.** Eine Bohrung „zentriert auf der Fläche“ oder „10 mm von dieser Kante“ bleibt richtig, wenn das Bauteil wächst; eine nach Augenmaß platzierte Bohrung nicht. Verwenden Sie Abhängigkeiten und Bemaßungen für das, was wichtig ist, und benennen Sie die wichtigen Werte als Parameter (geben Sie `width = 40` in ein beliebiges Wertefeld ein: siehe [Parameter und Ausdrücke](parameters.md)).
- **Bestimmen Sie Skizzen vollständig.** Unterbestimmte Skizzengeometrie wird blau gezeichnet, und die Skizzenpalette zeigt, wie viele Freiheitsgrade übrig sind; sobald keine mehr übrig sind, ändert die Geometrie ihre Farbe (weiß im standardmäßigen dunklen Design) und der Status lautet **Vollständig bestimmt** (siehe [Skizzieren und Abhängigkeiten](sketching.md)). Eine vollständig bestimmte Skizze ändert sich nur so, wie Sie es ihr sagen.
- **Halten Sie Skizzen einfach, lassen Sie Features die Arbeit tun.** Ein Rechteck und eine Extrusion, dann eine Verrundung, lassen sich leichter ändern als eine Skizze, die die abgerundete Kontur zeichnet. Bohrungen, Muster, Spiegelungen, Verrundungen und Fasen sind aus demselben Grund eigene Features.
- **Bauen Sie in einer sinnvollen Reihenfolge auf.** Zuerst die Grundform, dann die Features, die etwas hinzufügen oder per Schnitt abtragen, dann die abschließenden Features (Verrundungen, Fasen, Aushöhlen, Formschräge). Features hängen von den vorherigen ab, sodass sich eine frühe Änderung nach vorn auswirkt.
- **Setzen Sie Skizzen auf stabile Referenzen.** Eine Ursprungsebene (XY, XZ, YZ oder Oben, Vorne, Rechts) oder eine Konstruktionsebene ändert sich weniger als eine Fläche, die eine spätere Bearbeitung entfernen kann.

## Die Zeitleiste ist das Design

Die [Zeitleiste](ui-tour.md), der **Verlauf**-Streifen am unteren Rand des Fensters, listet jedes Feature in der Reihenfolge auf, in der es berechnet wird. Jedes Feature kann bearbeitet (Doppelklick), unterdrückt, umbenannt, umsortiert, wenn danach nichts verschoben wird, wovon es abhängt, und gelöscht werden; beim Löschen wird zuerst gefragt, wenn andere Features davon abhängen.

Ziehen Sie die **Rollback-Marke** zurück, um das Design so zu sehen, wie es in einem früheren Schritt war. Features nach der Marke bleiben erhalten und werden nicht gelöscht, und ein neues Feature wird an der Marke hinzugefügt. So fügen Sie früh im Design etwas hinzu (eine Skizze, die die späteren Features verwenden sollen), ohne den Rest neu aufzubauen.

Die Zeitleiste ist nicht der Rückgängig-Verlauf: Rückgängig und Wiederholen bewegen sich vor und zurück durch das, was Sie getan haben; die Zeitleiste ist das, woraus das Design besteht.

## Körper und Komponenten

Ein **Körper** ist eine zusammenhängende Form aus einem Volumenkörper oder aus Flächen. Ein Design kann viele Körper enthalten, und Features können einen neuen Körper erzeugen, vorhandene vereinigen, per Schnitt abtragen oder verschneiden.

Eine **Komponente** fasst Körper, Skizzen und Konstruktionsgeometrie mit eigenem Ursprung zusammen und kann mehrfach platziert werden; jede Platzierung ist ein **Vorkommen**. Das Bearbeiten einer Komponente ändert jedes Vorkommen von ihr; das Verschieben eines Vorkommens verschiebt nur diese Kopie. Die **aktive Komponente** (der Optionsknopf im [Browser](ui-tour.md)) erhält neue Skizzen und Features.

Daraus ergeben sich zwei Arbeitsweisen:

- **Ein Bauteil, mehrere Körper.** Für ein einzelnes Bauteil oder einige Bauteile, die gegeneinander konstruiert werden, modellieren Sie Körper in einem Design. Körper lassen sich schnell erzeugen und miteinander kombinieren, teilen oder durch Schnitte bearbeiten.
- **Komponenten und Gelenke.** Wenn Bauteile getrennte Einzelteile sind (sie bewegen sich, wiederholen sich oder kommen in eine Stückliste), machen Sie sie zu Komponenten: **Neue Komponente** oder **Komponenten aus Körpern erstellen**, um bereits modellierte Körper in Komponenten umzuwandeln. Verbinden Sie sie dann mit **Gelenken** (starr, Drehgelenk, Schubgelenk, Zylindergelenk, Stift-Nut, eben, Kugel) und treiben Sie die Bewegung an. Siehe [Komponenten und Gelenke](assemblies.md).

Mit Körpern zu beginnen und sie später in Komponenten umzuwandeln, ist ein üblicher Weg: Er hält das frühe Design schnell und erzeugt die Baugruppe, wenn ihre Struktur klar ist.

## Häufige Arbeitsabläufe

| Sie möchten | Beginnen mit | Lesen |
|---|---|---|
| Ein Bauteil von Grund auf modellieren | **Neue Skizze** (Skizze erstellen) auf einer Ursprungsebene, mit Abhängigkeiten und Bemaßungen versehen, Extrudieren oder Rotieren | [Skizzieren](sketching.md), [Volumenkörper-Features](features.md) |
| Ein Design erstellen, dessen Größe sich ändern lässt | Benutzerparameter, hinzugefügt mit **Parameter** (Parameter ändern), verwendet in Skizzenbemaßungen und Feature-Eingaben | [Parameter und Ausdrücke](parameters.md) |
| Eine Baugruppe aufbauen | In Komponenten umgewandelte Körper oder Neue Komponente, dann Gelenke | [Komponenten und Gelenke](assemblies.md) |
| Ein gebogenes Blechteil entwerfen | Ein Basisflansch aus einer Skizze, dann Flansche, Säume und Falze unter einer Blechregel | [Blech](sheet-metal.md) |
| Ein Kunststoffgehäuse entwerfen | Ein ausgehöhlter Körper, dann Ansätze, Lippe und Nut, Schnappverbindungen, Rippen | [Kunststoffteile](plastic.md) |
| An einem Bauteil aus einem anderen Programm arbeiten | Eine STEP-, IGES-, 3MF-, STL- oder OBJ-Datei als neues Design öffnen | [Import und Export](files.md) |
| Ein Design skripten oder an einen Agenten übergeben | Befehle in einem Skript für `solidcraft-cli` oder den MCP-Server | [Erste Schritte](getting-started.md#cli), [MCP](mcp.md) |

Alles, worauf Sie klicken, ist ein **Befehl** mit benannten Parametern, und die Symbolleiste, Skripte, die CLI und KI-Agenten führen alle dieselben Befehle aus. Ein im Fenster aufgebautes Design lässt sich mit `solidcraft-cli script` in ein Skript umwandeln, das es ohne das Fenster neu aufbaut (Designs mit Komponenten oder Gelenken werden dort noch nicht unterstützt).

## Begriffe, wenn Sie von einem anderen CAD-Programm kommen

Andere Programme verwenden für dieselben Ideen andere Wörter. SolidCraft verwendet für jede einen Begriff:

| SolidCraft | Sie kennen es vielleicht als |
|---|---|
| Zeitleiste (angezeigt als Verlaufsleiste) | Verlauf, Feature-Baum |
| Rollback-Marke | Rollback-Balken, Ende-des-Bauteils-Marke |
| Browser | Modellbaum, Feature-Baum, Designbaum |
| Körper | Volumenkörper, Flächenkörper |
| Komponente | Bauteil, Unterbaugruppe |
| Vorkommen | Instanz, Komponenteninstanz |
| Design | Dokument, Modell, Bauteildatei, Baugruppendatei |

Die vollständige Liste, mit dem, womit jeder Begriff nicht verwechselt werden darf, steht im [Glossar](../reference/glossary.md).

## Hilfe finden

- **Help (?) › Documentation** in der Titelleiste öffnet dieses Handbuch.
- **Help (?) › Keyboard Shortcuts** listet die Tastenkürzel auf; siehe auch [Tastenkürzel](shortcuts.md).
- Die [Befehlsreferenz](../reference/commands.md) beschreibt jeden Befehl und seine Parameter.
- **Problem melden** in der Titelleiste erstellt den Entwurf eines Fehlerberichts mit den Angaben, die die Maintainer brauchen, damit Sie ihn prüfen und auf GitHub einreichen; die App sendet selbst nichts.
- Fragen und Ideen: der [Discord](https://discord.gg/FtU4NQNVDH) und der [Issue-Tracker](https://github.com/tangency-labs/solidcraft/issues).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20solidcraft%20guide%2Fdesign-approach.md%20%28de%29&what=translation&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fdesign-approach.md&language=de&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20solidcraft%20guide%2Fdesign-approach.md%20%28de%29&what=English%20text&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fdesign-approach.md&language=de&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f).
