+++
title = "Fehlerbehebung unter Windows"
description = "Ein anderes Grafik-Backend ausprobieren, einen einfrierenden PC prüfen und einen nützlichen Problembericht zusammenstellen."
weight = 6
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

## Die App startet nicht oder schließt sich sofort

Probieren Sie ein anderes Grafik-Backend aus: den Weg, über den CamCraft sein Fenster zeichnet. Schließen Sie CamCraft, klicken Sie mit der rechten Maustaste auf die Windows-Verknüpfung, wählen Sie **Properties** und bearbeiten Sie **Target**. Lassen Sie den Pfad der ausführbaren Datei in Anführungszeichen und fügen Sie die Option nach dem schließenden Anführungszeichen an. Ein Beispiel, in dem Sie den Pfad durch den Ihrer Installation ersetzen:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Klicken Sie auf **Apply** und starten Sie diese Verknüpfung. Probieren Sie jeweils nur ein Backend aus:

- `--gpu-backend vulkan` verwendet Vulkan. Auf einem integrierten AMD-Adapter versucht CamCraft bereits Vulkan vor Direct3D 12. Wenn der Bildschirm bei automatischer Auswahl schwarz wird, starten Sie mit dieser Option.
- `--gpu-backend dx12` verwendet Direct3D 12, die native Grafikschnittstelle von Windows. Eine dedizierte Grafikkarte und ein Hybrid-Laptop versuchen dieses Backend weiterhin zuerst.
- `--gpu-backend gl` verwendet OpenGL, eine weitere Grafikschnittstelle, die helfen kann, wenn ein Treiber Probleme mit den anderen Backends hat.

Diese Optionen reparieren keinen Treiber und garantieren nicht, dass ein Backend auf Ihrem PC funktioniert. Notieren Sie, welche erfolgreich starten. Entfernen Sie die Option, um zur automatischen Auswahl zurückzukehren. Zu einer namentlich genannten Fehlermeldung siehe [Fehlerbehebung](@/guide/reference/troubleshooting.md).

## Der ganze PC friert ein oder der Bildschirm zeigt „Schnee“

Ein eingefrorener Desktop oder eine gestörte Anzeige kann auf einen Hänger des Grafiktreibers oder der Hardware hinweisen, der ausgelöst wird, während CamCraft seine 3D-Ansicht zeichnet. Das ist etwas anderes, als wenn sich nur das CamCraft-Fenster schließt. Das Symptom allein lässt nicht erkennen, welche Komponente fehlerhaft ist. Ein Bericht betraf einen Desktop-Ryzen 5 mit integrierter Radeon-Grafik; daraus folgt nicht, dass jeder ähnliche PC dasselbe Problem hat.

Speichern Sie Ihre Arbeit vor dem Testen. Führen Sie diese Prüfungen in der angegebenen Reihenfolge durch und ändern Sie dabei jeweils nur eine Sache:

1. Installieren Sie den neuesten geeigneten Grafiktreiber von [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) oder [NVIDIA](https://www.nvidia.com/en-us/drivers/), passend zu Ihrer Grafikhardware und Windows-Version. Starten Sie neu und versuchen Sie es erneut.
2. Die integrierte Grafik nutzt den Arbeitsspeicher des PCs mit. Wenn in Ihrem BIOS ein Speicherprofil **XMP** oder **EXPO** aktiviert ist, schalten Sie es versuchsweise aus, um mit den Standard-RAM-Einstellungen zu testen. Notieren Sie die ursprüngliche Einstellung, damit Sie sie wiederherstellen können. Wenn das Mainboard **UMA Frame Buffer Size** anbietet, ist die übliche Einstellung **Auto** der Ausgangspunkt. Probieren Sie eine manuelle Zuweisung von 2–4 GB nur aus, wenn der Hersteller des Mainboards sie unterstützt und Sie genügend RAM haben; die verfügbaren Optionen und passenden Größen hängen vom eingebauten RAM ab. Dies ist ein Diagnoseversuch, keine nachgewiesene Lösung gegen das Einfrieren. Er reserviert RAM für die Grafik und lässt weniger für Windows übrig. Siehe die [UMA-Hinweise von AMD](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Sehen Sie auf der Support-Seite des PC- oder Mainboard-Herstellers nach einem BIOS-Update. Befolgen Sie die Anweisungen dieses Herstellers für Ihr genaues Modell und lassen Sie die Stromversorgung während des gesamten Updates angeschlossen.
4. Vergleichen Sie die CPU- und Grafiktemperaturen mit den Grenzen des Hardwareherstellers. Beenden Sie den Test, wenn die Temperaturen über diese Grenzen steigen. Prüfen Sie die Kühlung und holen Sie sich Hardware-Support, wenn der PC instabil bleibt.

## Den PC selbst testen

Speichern Sie zuerst Ihre Arbeit und schließen Sie andere Anwendungen. Stresstests können einen instabilen PC einfrieren lassen oder neu starten. Diese Werkzeuge gibt es in kostenlosen Editionen für den privaten Gebrauch; sie werden als Möglichkeiten zur Diagnose genannt und nicht von CamCraft empfohlen:

| Tool | Was es prüft |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Testet den RAM nach dem Booten von einem USB-Laufwerk. Befolgen Sie die Anleitung zur USB-Einrichtung; das Schreiben des Test-Images löscht das ausgewählte USB-Laufwerk. |
| [OCCT](https://www.ocbase.com/occt) | Testet die Stabilität von CPU, RAM und Grafik mit Temperaturüberwachung. Führen Sie jeweils nur einen Test aus. |
| [HWiNFO64](https://www.hwinfo.com/) | Zeigt Hardwaresensoren an, einschließlich der CPU- und Grafiktemperaturen; führt selbst keinen Stresstest dieser Komponenten durch. |

Ein bestandener Test beweist nicht, dass jede Komponente und jeder Treiber in Ordnung ist. Notieren Sie Fehler und Temperaturen, statt einen einfrierenden PC wiederholt durch denselben Test zu zwingen.

## Was Sie uns senden sollten

Nennen Sie die **Version** von CamCraft, Ihre Windows-Version, welches Backend Sie ausprobiert haben und den genauen Schritt, bei dem der Fehler auftrat. Geben Sie an, ob sich nur CamCraft geschlossen hat oder der gesamte PC nicht mehr reagiert hat. Fügen Sie den Fehlertext und ein kleines Projekt bei, das den Fehler reproduziert, sofern Sie eines weitergeben können.

Drücken Sie **Windows+R**, geben Sie `dxdiag` ein, drücken Sie **Enter** und wählen Sie dann **Save All Information**. Der Bericht beschreibt Ihre Grafikhardware und Treiber. Er enthält den **PC-Namen**. Lesen Sie den Bericht, bevor Sie ihn weitergeben, und entfernen Sie persönliche Angaben, die Sie nicht veröffentlichen möchten.

CamCraft führt eine Protokolldatei, `%APPDATA%\camcraft\camcraft.log`, und schreibt dieselben Diagnosedaten in ein Terminal, aus dem es gestartet wurde. Jeder Start ergänzt die Datei. Um sie zu finden, drücken Sie **Windows+R**, geben Sie `%APPDATA%\camcraft` ein und drücken Sie **Enter**.

Um ein anderes Grafik-Backend auszuprobieren, öffnen Sie **Command Prompt** (`cmd.exe`) und führen Sie Folgendes mit dem Pfad Ihrer ausführbaren Datei aus:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Reproduzieren Sie das Problem und schließen Sie CamCraft. Prüfen Sie das Protokoll auf persönliche Angaben, bevor Sie es weitergeben. Friert der ganze PC ein, werden die letzten Meldungen möglicherweise nicht geschrieben.

Senden Sie den Bericht und das verfügbare Protokoll in einem [GitHub-Issue](https://github.com/NeoTech/Camcraft/issues) oder im [CamCraft Discord](https://discord.gg/bBWjkAgX5). Dort eingestellte Berichte können öffentlich sein.

## Windows on ARM und virtuelle Maschinen

Die Windows-Version ist ein x64-Build. Windows 11 on ARM führt ihn über x64-Emulation aus, was zusätzlichen Aufwand verursacht. Virtuelle Maschinen hängen außerdem von den Grafikadaptern und Treibern ab, die sie für Windows bereitstellen.

Eine gemeldete virtuelle ARM-Maschine unter Parallels führte CamCraft mit einem Software-Renderer aus, der auf der CPU zeichnet und langsamer war. Dies ist ein gemeldetes Ergebnis aus dieser Konfiguration, keine Kompatibilitätsgarantie für andere VMs oder ARM-PCs. Nennen Sie in Ihrem Bericht das VM-Produkt, die Windows-Version und den Grafikadapter.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
