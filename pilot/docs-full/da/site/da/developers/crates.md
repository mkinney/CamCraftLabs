+++
title = "Oversigt over crates"
description = "Workspacets crates, og hvordan de afhænger af hinanden."
weight = 1
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

CamCraft er et Cargo-workspace. Hver crate har ét ansvarsområde.

| Crate | Pakke | Rolle |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Gitre, slicing, 2D-områder, reparation af gitre |
| `crates/cl` | `camcraft-cl` | Strømmen af bevægelser for fræserpositioner (CL, cutter location) |
| `crates/tools` | `camcraft-tools` | Værktøjsbibliotek og værktøjslove |
| `crates/motion` | `camcraft-motion` | Generatorer af værktøjsbaner: 2D, 3D, boring, fleraksebearbejdning, drejning |
| `crates/sim` | `camcraft-sim` | Råmaterialesimulering samt verifikatoren |
| `crates/simview` | `camcraft-simview` | Det selvstændige `camcraft-sim`-program: `cl` simulerer snittene fra en CLFile i en råmaterialeboks; `check` bedømmer en postprocesseret G-kodefil til 3 akser op mod en maskinfil, en postprocessor og råmaterialet. Featuren `window` tilføjer `camcraft-sim-window`, som viser den kontrol ved siden af programmet |
| `crates/post` | `camcraft-post` | Postprocessormotoren til `.cps` og det selvstændige `post`-program |
| `crates/kernel` | `camcraft-kernel` | Grænsefladen til B-rep-kernen: en tynd `Kernel`-trait (primitiver, boolske operationer, offset, afrundinger, måling) og testbænken, der sammenligner kandidatmotorer |
| `crates/gcode` | `camcraft-gcode` | Parser af G-kode til 3-akset fræsning (RS-274/NGC, ISO 6983) til CL-værktøjsbaner |
| `crates/nclint` | `camcraft-nclint` | Kontrollerer postprocesseret G-kode mod reglerne for styringernes dialekter (JSON-data, der henviser til manualerne til styringerne); typede lint-kommandoer og CLI-programmet `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Trintyperne i en 2D-baneplanlægger (område, ledekurver, belastningsstyring, rækkefølge, forbindelse, indkørsel og udkørsel) og deres love |
| `crates/gpu` | `camcraft-gpu` | Grænsefladen til GPU-beregning uden skærm: enhedspolitik, test af kapabiliteter, fallback til CPU |
| `crates/i18n` | `camcraft-i18n` | Brugerfladens sprog: kataloget, dets parser og opslagsgrænsefladen `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Skallens designsystem: tematokens og temafiler, kontrol af kontrast, programmet `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Dokumentmodel i en Flecs ECS-verden, kommandoer med fortryd/annuller fortryd, operationer, postprocessering, programmet `camcraft-cli` og dets MCP-server |
| `crates/ui` | `camcraft-ui` | Desktopbrugerfladen i egui |
| `xtask` | `xtask` | Projektværktøjer: testgates, pakning og udgivelsestrin |

`assets/` indeholder postprocessorerne (`assets/posts/*.cps`), maskindefinitionerne (`assets/machines/*.mch`), ikoner til brugerfladen, skrifttyper og temaer. `testdata/` indeholder testmodellerne.

## Lagdeling

Lagdelingen er streng: **ui → app → flecs**. Paneler, widgets og dialogbokse i brugerfladen rører aldrig ECS-verdenen direkte; de sætter kommandoer i kø, og kun kommandoer og systemer i app-laget foretager rå Flecs-kald. ECS-komponenter erklæres ét sted, `crates/app/src/schema.rs`, og registreres for alle programmer ved opstart.

## Kodens opbygning

- Kildefiler holdes under cirka 400 linjer; en voksende fil opdeles langs grænsen mellem dens fagområder. Postprocessorscripts er undtaget: en `.cps`-fil er ét script, som postmotoren kører i sin helhed.
- Hvert modul begynder med en oprindelseskommentar på én linje: hvad det implementerer, og hvilken offentlig kilde det er skrevet ud fra.
- Ingen platformsspecifikke antagelser i kernekoden: den samme kildekode kan bygges på Windows, Linux og macOS.

## Aldrig nedbrud, aldrig utilsigtet indskæring i emnet

Projektets første regel: output er korrekt, eller også afvises det med en diagnostisk meddelelse. `unwrap()`, `expect()` og `panic!()` bruges ikke uden for tests; fejl håndteres eller sendes videre. Degenereret input (trekanter med arealet nul, ødelagte STEP-filer, meningsløse tolerancer) giver en klar fejlmeddelelse, ikke et nedbrud eller en hængning. Alt, som en kontrol for kollision eller en simulering markerer som usikkert, blokerer postprocesseringen.

## Clean room

CamCraft genimplementerer den adfærd, brugeren kan se (operationstyper, parametre, arbejdsgang), ud fra offentlig dokumentation, G-kodestandarder (RS-274, ISO 6983) og håndbøger i spåntagning. Ingen kode, tekst, ikoner, værktøjsbiblioteker eller postprocessorer fra leverandører læses eller kopieres, og nye algoritmer til værktøjsbaner skrives ud fra publiceret teknisk litteratur. Den fulde protokol står i `AGENTS.md`.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
