> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://docs.solidcraft.io/introduction.html>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://docs.solidcraft.io/introduction.html>.

> Inoffizielle, maschinell übersetzte PILOT-Fassung des SolidCraft-Handbuchs, nur zur Evaluierung. Nicht von einem Muttersprachler geprüft; nicht von SolidCraft befürwortet. Das englische Original ist maßgebend: <https://docs.solidcraft.io/introduction.html>.

# SolidCraft

SolidCraft ist eine quelloffene parametrische 3D-CAD-Anwendung, die in reinem Rust geschrieben ist. Zeichnen Sie eine Skizze auf einer Ebene, versehen Sie die Skizze mit Abhängigkeiten und Bemaßungen, machen Sie aus Konturen mit Features auf einer Zeitleiste Volumenkörper und ändern Sie einen Parameter, um zuzusehen, wie die gesamte Zeitleiste neu aufgebaut wird.

![Die Beispielplatte in SolidCraft](generated/sample-plate.png)

Es läuft als:

- eine **Desktop-App** für Windows und Linux (egui + wgpu);
- eine **Web-App** im Browser (wasm, WebGPU oder WebGL2), [hier ausprobieren](app/);
- eine **headless CLI**, `solidcraft-cli`, die Befehlsskripte ausführt, misst und exportiert;
- ein **MCP-Server**, mit dem KI-Agenten modellieren, headless oder indem sie die laufende App steuern.

Alles, was der Benutzer tun kann, ist ein *Befehl* mit JSON-Parametern. Die Symbolleiste, die Dialoge, Skripte, die CLI, der Steuerkanal und MCP führen alle dieselben Befehle aus. Alles, was Sie anklicken können, können Sie daher auch skripten, testen oder an einen Agenten übergeben.

SolidCraft befindet sich noch in einer frühen Phase. Skizzieren, Volumenkörper-Modellierung, Parameter, Komponenten mit Gelenken, Blech und eine Teilmenge für Kunststoffgehäuse funktionieren; Flächen, Zeichnungen, CAM und Simulation sind zurückgestellt. Die [Roadmap](https://github.com/bherbruck/solidcraft/blob/main/ROADMAP.md) enthält die Einzelheiten, die [Feature-Liste](dev/features.md) führt jeden Befehl nach Bereich auf, und die [Referenztests](dev/oracle.md) prüfen Modellierungsergebnisse gegen analytische Werte und FreeCAD-Werte.

Neue Designs werden als `.sc` gespeichert. Vorhandene `.solidcraft`-Designs lassen sich weiterhin öffnen, und Speichern behält ihren Namen bei; die Befehle von `solidcraft-cli` behalten ihre Namen und ihr Verhalten.

Dieses Buch hat zwei Hälften: den **Benutzerleitfaden** für Personen, die mit SolidCraft modellieren, und den **Entwicklerleitfaden** für Personen, die an SolidCraft arbeiten. Die [Befehlsreferenz](reference/commands.md) wird bei jedem Build aus dem Code erzeugt.

SolidCraft steht unter der Lizenz MIT OR Apache-2.0. Es ist unabhängig: Das Verhalten wird aus öffentlicher Dokumentation, allgemeinen CAD-Konventionen und Rückmeldungen von Benutzern entworfen, und Referenztests verwenden analytische Werte und Open-Source-Werkzeuge. SolidCraft ist weder mit Autodesk, Dassault Systèmes, PTC noch mit einem anderen CAD-Hersteller verbunden; Produktnamen wie Fusion, SolidWorks und Onshape sind Marken ihrer jeweiligen Inhaber und werden nur genannt, um die Kompatibilität zu beschreiben.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20solidcraft%20introduction.md%20%28de%29&what=translation&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fintroduction.md&language=de&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20solidcraft%20introduction.md%20%28de%29&what=English%20text&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fintroduction.md&language=de&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f).
