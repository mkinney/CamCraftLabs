+++
title = "FAQ"
description = "Schnelle Antworten und wo Sie Hilfe finden."
weight = 7
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

## CamCraft startet unter Windows nicht, oder mein PC friert ein. Was soll ich versuchen?

Beginnen Sie mit [Fehlerbehebung unter Windows](@/guide/reference/windows-troubleshooting.md). Dort werden die Optionen für das Grafik-Backend und Prüfungen bei einem einfrierenden PC erklärt, und es steht dort, was in einen Problembericht gehört. Wenn CamCraft eine Ablehnungsmeldung anzeigt, schlagen Sie sie unter [Fehlerbehebung](@/guide/reference/troubleshooting.md) nach.

## Mein vom Postprozessor ausgegebenes Programm sieht in einem Online-G-Code-Viewer falsch aus

Vergleichen Sie das Programm zuerst mit der Ansicht der Werkzeugbahn in CamCraft. Wenn die Ansicht der Werkzeugbahn richtig aussieht, prüfen Sie die Einstellungen Ihres Viewers, bevor Sie einen Fehler im Postprozessor melden:

- **Dreh- oder Durchmessermodus**: Schalten Sie bei Programmen zum Fräsen den Dreh-/Durchmessermodus aus (zum Beispiel halbiert **Diameter Mode (Lathe)** in NC Viewer die X-Werte und verzerrt Bögen).
- **Einheiten**: Stimmen Sie die Einheiten des Viewers (`mm` oder `inch`) auf die Ausgabe Ihres Postprozessors ab.
- **Modus für Bogenmittelpunkte**: Stimmen Sie `G90.1` (Absolutmaß) oder `G91.1` (inkremental) auf das ab, was der Postprozessor ausgibt.

Wenn das Programm nach der Prüfung dieser Einstellungen immer noch falsch aussieht, geben Sie in Ihrem Fehlerbericht den Namen des Postprozessors an und fügen Sie die Projektdatei und den ausgegebenen G-Code bei.

<a id="support-camcraft"></a>

## CamCraft unterstützen

Unterstützen Sie CamCraft über [GitHub Sponsors](https://github.com/sponsors/NeoTech) oder mit einer [Spende auf Ko-fi](https://ko-fi.com/camcraft).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
