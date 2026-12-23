+++
title = "5-Achs simultan"
description = "Swarf, Flow, Kontur und Schruppen mit bewegter Werkzeugachse: Voreilung, seitliches Schwenken und die Schwenkgrenze."
weight = 4
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Bei der simultanen 5-Achs-Bearbeitung **bewegt sich die Werkzeugachse relativ zum Bauteil**, während die Linearachsen folgen. Die Maschine kann den Kopf, das Werkstück oder beides drehen. CamCraft hat dafür acht Arbeitsgänge: 5-Achs-Kontur, 5-Achs-Parallel, 5-Achs-Flow, Swarf, Advanced Swarf, Mehrachsiges Schruppen, Mehrachsige Kontur und Mehrachsiges Entgraten, alle in der Gruppe **Multi-axis**. Einstellungen, Standardwerte, Voreilung, seitliches Schwenken, maximales Schwenken, Schaftvermeidung und Ablehnungen jedes Arbeitsgangs stehen in der Referenz [Mehrachsige Arbeitsgänge](@/guide/multi-axis/operations-multiaxis.md). Diese Seite behandelt, was diese Referenz auslässt: was Maschine und Postprozessor bieten müssen, die Prüfungen und ein Rezept.

## Voraussetzungen

- Eine Maschine mit Schwenken in zwei Richtungen: `tilthead.mch` ist die einzige mitgelieferte Datei mit zwei schwenkenden Drehachsen. Der Beispiel-Dreh-Schwenktisch `ac-trunnion-mach4.mch` schwenkt mit A und dreht das Bauteil mit C, aber sein Postprozessor `mach4.cps` lehnt eine simultane Bewegung ab. Die Dateien für Doosan und microARC 4 haben einen einzelnen A-Maschinentisch, der eine Stellung nur in der Ebene quer zu A erreichen kann; die Maschinenprüfung lehnt eine Stellung ab, die er nicht erreichen kann.
- Ein Postprozessor, der TCP ausgibt: `fanuc.cps` oder `doosan-dnm.cps`. Allen anderen mitgelieferten Postprozessoren fehlt dieser simultane 5-Achs-Modus. Die Postprozessoren für Tormach und Haas unterstützen die kontinuierliche Bearbeitung mit A um X, was ein anderer Modus ist. Der Postprozessor für Mach4 unterstützt nur indexierte AC-Bearbeitung. Der Postprozessor für Haas gibt auf einem Dreh-Schwenktisch mit A B auch einen Simultanabschnitt ohne TCP aus: Er berechnet die Gelenkstellungen selbst und schreibt sie in G93 mit inverser Zeit (siehe [Ausgabe mit dem Postprozessor](@/guide/check-and-post/posting.md)).

## Checks

Siehe [Prüfungen](@/guide/multi-axis/checks.md). Kurz gesagt: Die Maschinenprüfung bewertet die Bewegungen mit angestellten Achsen anhand der Verfahrwege der Drehachsen, die Reichweitenregeln für das geneigte Werkzeug bewerten Schaft und Werkzeughalter gegenüber Bauteil und Spannvorrichtungen, und die Rohteilsimulation bewertet keine Programme mit angestellten Achsen.

## Rezept: Schlichten einer Regelflächenwand mit Swarf

1. Richten Sie `tilthead.mch` mit `fanuc.cps` oder `doosan-dnm.cps` ein.
2. Importieren Sie ein Bauteil mit einer Regelflächenwand (eine beschaufelte oder konisch geneigte Seitenwand).
3. Fügen Sie **Swarf** mit einem Werkzeug vom Typ Kugelkopffräser hinzu. Lassen Sie den Voreilwinkel und das seitliche Schwenken auf null, setzen Sie Max tilt auf 90 und lassen Sie **Stepover** leer, damit Cusp height den Wert bestimmt.
4. Führen Sie den Arbeitsgang aus. Wenn das Modell doppelt gekrümmt ist, nennt die Ablehnungsmeldung dies; verwenden Sie dann stattdessen **5-Axis Parallel**.
5. Führen Sie den Postprozessor aus und lesen Sie dann vor dem Zerspanen die Maschinenprüfung und alle Warnungen.

## Nicht implementiert

- Allgemeine Vermeidung von Singularitäten für beliebige Maschinenkonfigurationen. Der unterstützte A/B-Gelenklöser behält seinen vorherigen Zustand bei und lehnt Zweigwechsel im Schnitt ab, bildet aber nicht die Drehachsendynamik jeder CNC-Steuerung nach.
- Eine vollständige Kollisionssimulation des Maschinenkörpers. Ein angegebener Körper der Arbeitsspindel wird bei den Prüfungen der Spannvorrichtungen berücksichtigt; das weist nicht nach, dass für jeden Maschinenkopf, Maschinentisch, jedes Kabel oder jede andere Komponente ein Sicherheitsabstand besteht.
- Bewertung eines Programms mit angestellten Achsen in der Rohteilsimulation.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
