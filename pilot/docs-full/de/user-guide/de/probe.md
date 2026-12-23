> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Messtaster-Arbeitsgang: wo jeder Postprozessor das Ergebnis speichert

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

Der Arbeitsgang Probe tastet das Bauteil mit einem Messtaster an und misst es. Im Modus **Bore** und im Modus **Boss** misst er die Mitte des Features in X und Y und außerdem den Durchmesserfehler in X und Y: die gemessene Breite minus den Nenndurchmesser, in der Einheit des Programms (mm oder inch). Ein positiver Fehler bedeutet, dass das Feature größer als das Nennmaß ist, ein negativer Fehler, dass es kleiner ist.

Das Programm speichert jeden Wert in einem Parameter der CNC-Steuerung. Die Tabelle nennt die Parameter für jeden Postprozessor. Bei einer Bohrung oder einem Zapfen sind die Mittenabweichungen die ersten beiden Parameter (X, dann Y), und die Durchmesserfehler sind die nächsten beiden.

| Postprozessor | Mittenabweichung X, Y | Durchmesserfehler X, Y | Wo Sie die Werte ablesen |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Eine `DEBUG`-Zeile für jeden Wert, ohne Stopp |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Eine `DEBUG`-Zeile für jeden Wert, ohne Stopp |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Nur beim reinen Messen: Der `#3006`-Stopp nennt sie |
| Haas | `#190`, `#191` | `#192`, `#193` | Nur beim reinen Messen: Der `#3006`-Stopp nennt sie |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Nur beim reinen Messen: Der `#3006`-Stopp nennt sie |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Nur beim reinen Messen: Der `#3006`-Stopp nennt sie |
| Mazak | `#190`, `#191` | `#192`, `#193` | Nur beim reinen Messen: Der Stopp-Kommentar vor `M00` nennt sie |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Nur beim reinen Messen: Die `MSG` vor `M0` nennt sie |

- Beim Haas-Postprozessor ist der erste Parameter die Postprozessor-Option `probeResultVar` (190, wenn sie nicht gesetzt ist). Die Durchmesserfehler folgen auf die Abweichungen: Mit `probeResultVar` 500 sind es `#502` und `#503`. Ein Wert, der außerhalb der gemeinsamen Variablen (`#100`-`#199`, `#500`-`#999`) oder auf einer Auslösevariable landen würde, wird bei der Ausgabe mit dem Postprozessor abgelehnt.
- Die CNC-Steuerungen im Fanuc-Stil (Fanuc, Haas, Doosan DNM, Mach4, Mazak) und die Siemens 840D zeigen eine Meldung nur zusammen mit einem Stopp an. Wenn der Arbeitsgang einen Werkstücknullpunkt setzt, hält das Programm für die Werte nicht an: Lesen Sie die Parameter auf der Variablenseite der CNC-Steuerung ab.
- Der Durchmesserfehler wird nur gemeldet. Für ihn gibt es keine Toleranzprüfung, und er ändert weder einen Werkstücknullpunkt noch eine Werkzeugkorrektur.
- Eine Nut oder ein Rechteck, das nur in einer Achse gemessen wird, hat nur eine Abweichung und einen Durchmesserfehler: Bei einer Y-Nut sind es `#190` und `#191`.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28de%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28de%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
