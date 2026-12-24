+++
title = "Spanabfuhr und Kühlmittel"
description = "Späne aus tiefen Schnitten herausbekommen und die Kühlmitteleinstellungen, die CamCraft schreibt."
weight = 5
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

## Die Grundlagen

**Späne müssen aus dem Schnitt heraus.** Ein Span, der in einer tiefen Tasche oder Nut bleibt, wird erneut geschnitten. Das erhitzt die Schneide, verkratzt die Oberfläche und kann das Werkzeug verklemmen. Das Risiko wächst mit der Tiefe, bei schmalen Nuten (wo die Späne nirgendwohin können) und bei klebenden Werkstoffen.

**Tiefe Taschen und Nuten.** Schneiden Sie in Stufen mit begrenzter Tiefe statt über die volle Span-Nutlänge. In einer Nut können die Späne nur durch die Spannut entweichen. Verwenden Sie daher einen leichteren Schnitt, eine geringere Schnitttiefe oder ein Werkzeug mit kleinerer Schneidenzahl.

**Tieflochbohren mit Entspanen.** In einer tiefen Bohrung macht der Bohrer zwischen den Bohrhüben einen teilweisen oder vollständigen Rückzug, damit die Späne entfernt werden und das Kühlmittel die Spitze erreichen kann. Eine Bohrung, die tiefer als einige Durchmesser ist, braucht das normalerweise.

**Luft, Sprühnebel oder Flutkühlung.** Kühlmittel im Vollstrahl kühlt, spült die Späne weg und eignet sich für Stahl und tiefe Schnitte. Sprühnebel wirkt schwächer. Ein Luftstrahl entfernt Späne und vermeidet den Thermoschock, den unterbrochene Kühlung bei Hartmetall verursacht; er ist eine gängige Wahl für Aluminium und Kunststoffe. Die Innenkühlung durch das Werkzeug bringt Flüssigkeit an die Spitze einer tiefen Bohrung.

## Was CamCraft tut

- **Tieflochbohren.** Beim Bohren-Arbeitsgang bietet **Cycle** die Optionen **Peck** zum Spanbrechen und **Deep peck (full retract)** für den vollständigen Rückzug zwischen den Bohrhüben, neben Bearbeitungszyklen zum Bohren, Gewindebohren und Ausdrehen. **Peck depth** legt die Zustellung je Hub fest. **Dwell at bottom** gilt für Bearbeitungszyklen, die dies unterstützen.
- **Stepdown** begrenzt die Tiefe je Ebene in Taschen und Nuten.
- **Coolant** wird je Arbeitsgang gewählt: **Off**, **Flood**, **Mist**, **Air** oder **Through tool**. Der Postprozessor schaltet für den Arbeitsgang den maschineneigenen Code ein. **Air** ist ein Luftstrahl, der Späne ohne Flüssigkeit entfernt. Eine Auswahl, für die die Maschine keinen Code angibt, etwa Luft an einer Maschine ohne Eintrag für Luft oder Innenkühlung durch das Werkzeug an einer Maschine ohne diese Funktion, sperrt den Postprozessor, wobei die Auswahl beim Namen genannt wird, statt dass ein erratener Code geschrieben wird. Die Kühlmittelarten werden in der Maschinendatei deklariert; siehe [Maschinentypen](@/guide/check-and-post/machines.md). Eine Maschine, deren einziges Kühlmittel Luft ist, beginnt neue Arbeitsgänge mit **Air**.
- **Die Voreinstellung kommt von der Maschine.** Ein neuer Arbeitsgang beginnt mit dem Kühlmittel, das seine Maschinendatei als Voreinstellung angibt. Die Fräsen mit Grbl, grblHAL, TinyG und Sienci AltMill beginnen neue Arbeitsgänge mit **Off**: Die meisten Hobbyfräsen haben keine Flutkühlung, und ihr M8-Pin ist oft nicht verdrahtet oder steuert etwas anderes. Flood und Mist bleiben für eine Fräse, die sie hat, wählbar. Eine Maschinendatei, die keine Voreinstellung angibt, beginnt neue Arbeitsgänge mit **Flood** oder, wenn sie keine Flutkühlung angibt, mit ihrem ersten Kühlmittel. Ein Arbeitsgang behält das Kühlmittel, das er speichert, sodass der Postprozessor ein vorhandenes Dokument wie bisher ausgibt.
- **Ein Dokument behält seine eigene Kopie der Maschine.** Ein Dokument, das gespeichert wurde, bevor es diese Voreinstellung gab, beginnt neue Arbeitsgänge weiterhin mit **Flood**. Wählen Sie die Maschine in der Maschinenauswahl erneut aus, um ihre Voreinstellung zu erhalten.

CamCraft modelliert keine Späne und kann Ihnen daher nicht sagen, dass sich eine Nut mit Spänen zusetzen wird. Beurteilen Sie den ersten Schnitt.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
