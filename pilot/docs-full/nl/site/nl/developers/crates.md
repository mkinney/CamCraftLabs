+++
title = "Overzicht van de crates"
description = "De crates van de workspace en hoe ze van elkaar afhangen."
weight = 1
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

CamCraft is een Cargo-workspace. Elke crate heeft één verantwoordelijkheid.

| Crate | Pakket | Rol |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Rasters, in lagen snijden, 2D-gebieden, rasterreparatie |
| `crates/cl` | `camcraft-cl` | De stroom van cutter-location-bewegingen (CL) |
| `crates/tools` | `camcraft-tools` | Gereedschapsbibliotheek en gereedschapswetten |
| `crates/motion` | `camcraft-motion` | Generatoren voor gereedschapsbanen: 2D, 3D, boren, meerassig, draaien |
| `crates/sim` | `camcraft-sim` | Simulatie van het ruwe materiaal en de verifier |
| `crates/simview` | `camcraft-simview` | De zelfstandige binary `camcraft-sim`: `cl` verspaant een blok uitgangsmateriaal volgens een CLFile; `check` beoordeelt een gepost 3-assig G-codebestand aan de hand van een machinebestand, een post en het uitgangsmateriaal. De feature `window` voegt `camcraft-sim-window` toe, dat die controle naast het programma toont |
| `crates/post` | `camcraft-post` | De engine voor `.cps`-postprocessors en de zelfstandige binary `post` |
| `crates/kernel` | `camcraft-kernel` | De koppellaag voor de B-rep-kernel: een dunne `Kernel`-trait (primitieven, booleaanse bewerkingen, offset, overgangsvlakken, meten) en de testbank die kandidaat-engines vergelijkt |
| `crates/gcode` | `camcraft-gcode` | Parser die G-code voor 3-assig frezen (RS-274/NGC, ISO 6983) omzet in CL-gereedschapsbanen |
| `crates/nclint` | `camcraft-nclint` | Controleert geposte G-code aan de hand van de dialectregels van besturingen (JSON-gegevens die de handleidingen van de besturingen citeren); getypeerde lint-commando's en de CLI-binary `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | De typen van de fasen van één 2D-baanplanner (gebied, geleidingscurven, belastingsregeling, volgorde, verbinding, ingang en uitgang) en hun wetten |
| `crates/gpu` | `camcraft-gpu` | De koppellaag voor GPU-berekeningen zonder scherm: apparaatbeleid, detectie van mogelijkheden, terugval op de CPU |
| `crates/i18n` | `camcraft-i18n` | Interfacetalen: de catalogus, de bijbehorende parser en de koppellaag voor het opzoeken met `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Het ontwerpsysteem van de shell: thematokens en themabestanden, contrastcontroles, de binary `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Documentmodel op een Flecs ECS-wereld, commando's met ongedaan maken/opnieuw uitvoeren, bewerkingen, posten, de binary `camcraft-cli` en de bijbehorende MCP-server |
| `crates/ui` | `camcraft-ui` | De desktopinterface op basis van egui |
| `xtask` | `xtask` | Projectgereedschap: de testgates, het verpakken en de releasestappen |

`assets/` bevat de postprocessors (`assets/posts/*.cps`), machinedefinities (`assets/machines/*.mch`), UI-pictogrammen, lettertypen en thema's. `testdata/` bevat de testmodellen.

## Gelaagdheid

De gelaagdheid is strikt: **ui → app → flecs**. Panelen, widgets en dialoogvensters van de UI benaderen de ECS-wereld nooit rechtstreeks; ze zetten commando's in de wachtrij, en alleen commando's en systemen in de app-laag doen rechtstreekse Flecs-aanroepen. ECS-componenten worden op één plaats gedeclareerd, `crates/app/src/schema.rs`, en worden bij het opstarten voor elke binary geregistreerd.

## Opbouw van de code

- Bronbestanden blijven onder ongeveer 400 regels; een groeiend bestand wordt gesplitst langs de grenzen van zijn domein. Postprocessorscripts zijn uitgezonderd: een `.cps`-bestand is één script dat de post-engine in zijn geheel uitvoert.
- Elke module begint met een herkomstcommentaar van één regel: wat de module implementeert en op basis van welke openbare bron ze is geschreven.
- Geen platformspecifieke aannames in de kerncode: dezelfde broncode kan op Windows, Linux en macOS worden gebouwd.

## Nooit crashen, nooit ongewenst in het werkstuk snijden

De eerste regel van het project: de uitvoer is correct, of wordt geweigerd met een diagnosemelding. `unwrap()`, `expect()` en `panic!()` worden niet buiten tests gebruikt; fouten worden afgehandeld of doorgegeven. Gedegenereerde invoer (driehoeken zonder oppervlakte, beschadigde STEP-bestanden, onzinnige toleranties) geeft een nette foutmelding, geen crash en geen vastloper. Alles wat een botsingscontrole of simulatie als onveilig markeert, blokkeert het posten.

## Cleanroom

CamCraft implementeert het voor de gebruiker zichtbare gedrag (soorten bewerkingen, parameters, werkwijze) opnieuw op basis van openbare documentatie, G-codenormen (RS-274, ISO 6983) en handboeken voor de verspaning. Er worden geen code, teksten, pictogrammen, gereedschapsbibliotheken of postprocessors van leveranciers gelezen of gekopieerd, en nieuwe algoritmen voor gereedschapsbanen worden geschreven op basis van gepubliceerde technische literatuur. Het volledige protocol staat in `AGENTS.md`.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
