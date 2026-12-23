+++
title = "Mehrachsbearbeitung"
description = "Mehrachsbearbeitung mit Teilen und simultan: was CamCraft für jede Art tut, wie Sie sie einrichten und was geprüft wird."
sort_by = "weight"
weight = 5
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Die Mehrachsbearbeitung ergänzt die drei Linearachsen um Drehachsen. Dieser Abschnitt behandelt die vier Arten der Mehrachsbearbeitung, was CamCraft für jede tut, was Sie einrichten und was es prüft, bevor ein Programm ausgegeben wird. Er beschreibt das Programm auf `main` und sagt offen, wo eine Funktion noch nicht existiert.

| Art | Die Drehachsen | Bezeichnung in CamCraft | Seite |
|---|---|---|---|
| 4-Achs mit Teilen (3+1) | Eine Drehachse dreht auf einen festen Winkel, dann 3-Achs-Zerspanung | Eine geschwenkte Ebene (3+2) nur mit dem Winkel A | [Bearbeitung mit Teilen](@/guide/multi-axis/indexed.md) |
| 5-Achs mit Teilen (3+2) | Zwei Drehachsen halten eine feste Orientierung, dann 3-Achs-Zerspanung | Eine geschwenkte Ebene (3+2) mit A und B | [Bearbeitung mit Teilen](@/guide/multi-axis/indexed.md) |
| 4-Achs kontinuierlich | Eine Drehachse dreht während der Zerspanung | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Kontinuierliche 4-Achs-Bearbeitung](@/guide/multi-axis/continuous-4-axis.md) |
| 5-Achs simultan | Alle Achsen bewegen sich gleichzeitig | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Simultane 5-Achs-Bearbeitung](@/guide/multi-axis/simultaneous-5-axis.md) |

Lesen Sie zuerst [Maschinen, Kinematik und TCP](@/guide/multi-axis/machines-and-tcp.md): Welche Maschinendatei Sie laden, entscheidet, was erlaubt ist, und der gewählte Postprozessor entscheidet, ob geschwenkte Bewegungen überhaupt ausgegeben werden. Die Liste der [Prüfungen](@/guide/multi-axis/checks.md) nennt, was abgelehnt wird und was nur eine Warnung auslöst.

## Ausgelieferte Maschinen mit einer Drehachse

Von den Maschinendateien in `assets/machines/` geben sechs eine Drehachse an. Jede andere ausgelieferte Maschine ist 3-achsig (oder eine Drehmaschine).

| Maschinendatei | Drehachsen | Hinweise |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + Rundtisch) | A um X, Verfahrweg von -360000 bis 360000 Grad, kein `nose_to_axis` | Ein Rundtisch. Gehört zu `doosan-dnm.cps`. Der Katalog gibt kein Maß von der Spindelnase zur Achse an, daher wird jeder Arbeitsgang abgelehnt, bis die Aufspannung einen eigenen Wert angibt (`SetSetupNoseToAxis`). Die einfache 3-Achs-Maschine ist `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A um X, keine Grenze für den Verfahrweg von A angegeben, `nose_to_axis` 10.6 Zoll | Ein Rundtisch. Gehört zu `tormach.cps`, das A zum Teilen nutzt und ein A ausgibt, das sich innerhalb eines Arbeitsgangs dreht (`G93`). Die Datei gibt für A eine Geschwindigkeit von 360 Grad pro Minute an. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A um X (`table_rh`), keine Grenze für den Verfahrweg von A angegeben, `nose_to_axis` 457.6 mm | Ein Rundtisch. Gehört zu `haas.cps`, das A zum Teilen nutzt und ein A ausgibt, das sich innerhalb eines Arbeitsgangs dreht (`G93`). Die Datei gibt für A eine Geschwindigkeit von 4500 Grad pro Minute an. Die einfache 3-Achs-Maschine ist `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5-Achs mit Schwenkkopf) | A um X und B um Y, jeweils -120 bis 120 Grad, beide tragen den Kopf | Schwenken in Kopf-Kopf-Bauweise. Die 5-Achs-Maschine in dieser Sammlung. |
| `ac-trunnion-mach4.mch` (5-Achs mit AC-Dreh-Schwenktisch (Mach4, Beispiel)) | A um X, -120 bis 30 Grad, trägt C um Z, -720 bis 720 Grad | Dreh-Schwenktisch in Tisch-Tisch-Bauweise für `mach4.cps`, ohne Werkzeugspitzenführung. Ein Beispiel: Jede Zahl ist erfunden. Ersetzen Sie daher die Verfahrwege, den A-Drehpunkt und den C-Versatz durch die gemessenen Werte Ihrer Maschine. |
| `millturn.mch` (5-Achs-Komplettbearbeitung) | C um Z, -360 bis 360 Grad | Dreh-Fräsen (angetriebene Werkzeuge); eine C-Achse schwenkt nichts. |

Um Ihrer eigenen Maschinendatei eine Drehachse hinzuzufügen, folgen Sie [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): Geben Sie das Drehachsenteil mit seiner Richtung `axis`, seinem `travel` in Grad und (bei einem Maschinentisch, der das Werkstück dreht) seinem `nose_to_axis` an.

## Verwandte Seiten

- Ein vollständiger Auftrag mit indexierter Bearbeitung auf der Tormach 770MX und dem microARC 4, vom Modell bis zum ausgegebenen Programm, steht in [Ihr erstes 4-Achs-Teil](@/guide/getting-started/first-4axis-part.md).
- Ein Auftrag mit kontinuierlicher Bearbeitung auf derselben Maschine, vom Modell bis zum ausgegebenen Programm und einem Luftschnitt, steht in [Ihr erstes kontinuierliches 4-Achs-Programm](@/guide/getting-started/first-continuous-4axis-part.md).
- Die Referenz zu den einzelnen Arbeitsgängen der Mehrachsbearbeitung steht in [Mehrachs-Arbeitsgänge](@/guide/multi-axis/operations-multiaxis.md).
- Was jeder Maschinentyp für Aufspannungen und Arbeitsgänge bedeutet, steht in [Maschinentypen](@/guide/check-and-post/machines.md).
- Wenn die Ausgabe durch den Postprozessor abgelehnt wird, siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
