+++
title = "Mapa de crates"
description = "Els crates de l'espai de treball i com depenen els uns dels altres."
weight = 1
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

CamCraft és un espai de treball de Cargo. Cada crate s'ocupa d'un sol aspecte.

| Crate | Paquet | Funció |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Malles, seccionament en llesques, regions 2D, reparació de malles |
| `crates/cl` | `camcraft-cl` | El flux de moviments de posició de la fresa (CL) |
| `crates/tools` | `camcraft-tools` | Biblioteca d'eines i lleis de les eines |
| `crates/motion` | `camcraft-motion` | Generadors de trajectòries de l'eina: 2D, 3D, trepatge, multieix, tornejat |
| `crates/sim` | `camcraft-sim` | Simulació de la peça en brut i el verificador |
| `crates/simview` | `camcraft-simview` | El binari autònom `camcraft-sim`: `cl` fa el tall d'un CLFile en una peça en brut en forma de caixa; `check` avalua un fitxer de codi G de 3 eixos generat pel postprocessador respecte a un fitxer de màquina, un postprocessador i la peça en brut. La característica `window` afegeix `camcraft-sim-window`, que mostra aquesta comprovació al costat del programa |
| `crates/post` | `camcraft-post` | El motor de postprocessadors `.cps` i el binari independent `post` |
| `crates/kernel` | `camcraft-kernel` | La interfície amb el nucli B-rep: un trait `Kernel` prim (primitives, operacions booleanes, decalatge, arrodoniments i unions, mesura) i el banc de proves que compara els motors candidats |
| `crates/gcode` | `camcraft-gcode` | Analitzador de codi G de fresatge de 3 eixos (RS-274/NGC, ISO 6983) que el converteix en trajectòries de l'eina CL |
| `crates/nclint` | `camcraft-nclint` | Comprova el codi G generat pel postprocessador segons les regles del dialecte de cada control numèric (dades JSON que citen els manuals dels controls); ordres de comprovació tipades i el binari CLI `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Els tipus de les etapes d'un planificador de trajectòries 2D (regió, corbes guia, control de càrrega, ordre, moviment d'unió entre passades, entrada i sortida) i les seves lleis |
| `crates/gpu` | `camcraft-gpu` | La interfície de càlcul per GPU sense pantalla: política de dispositius, detecció de capacitats, alternativa per CPU |
| `crates/i18n` | `camcraft-i18n` | Idiomes de la interfície: el catàleg, el seu analitzador i el punt de consulta `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | El sistema de disseny de l'entorn gràfic: variables i fitxers de tema, comprovacions de contrast, el binari `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Model del document sobre un món ECS de Flecs, ordres amb desfer i refer, operacions, postprocessament, el binari `camcraft-cli` i el seu servidor MCP |
| `crates/ui` | `camcraft-ui` | La interfície d'escriptori egui |
| `xtask` | `xtask` | Utilitats del projecte: les portes de proves, l'empaquetament i els passos de publicació |

`assets/` conté els postprocessadors (`assets/posts/*.cps`), les definicions de màquines (`assets/machines/*.mch`), les icones de la interfície, els tipus de lletra i els temes. `testdata/` conté els models de prova.

## Capes

La separació en capes és estricta: **ui → app → flecs**. Els panells, els ginys i els quadres de diàleg de la interfície no toquen mai el món ECS directament; posen ordres a la cua, i només les ordres i els sistemes de la capa app fan crides directes a Flecs. Els components ECS es declaren en un sol lloc, `crates/app/src/schema.rs`, i es registren per a tots els binaris en arrencar.

## Forma del codi

- Els fitxers font es mantenen per sota d'unes 400 línies; un fitxer que creix es divideix seguint els límits del seu domini. Els scripts dels postprocessadors en queden exempts: un fitxer `.cps` és un sol script que el motor de postprocessadors executa sencer.
- Cada mòdul comença amb un comentari de procedència d'una línia: què implementa i a partir de quina font pública s'ha escrit.
- Cap suposició específica d'una plataforma al codi central: el mateix codi font es compila a Windows, Linux i macOS.

## Mai cap fallada del programa, mai cap tall no desitjat dins de la peça

La primera regla del projecte: la sortida és correcta, o es rebutja amb un diagnòstic. `unwrap()`, `expect()` i `panic!()` no es fan servir fora de les proves; els errors es gestionen o es propaguen. Les entrades degenerades (triangles d'àrea zero, fitxers STEP malmesos, toleràncies sense sentit) donen un error clar, no una fallada del programa ni un bloqueig. Qualsevol cosa que una comprovació de col·lisió o una simulació marqui com a insegura impedeix el postprocessament.

## Sala neta

CamCraft reimplementa el comportament visible per a l'usuari (tipus d'operació, paràmetres, flux de treball) a partir de documentació pública, normes de codi G (RS-274, ISO 6983) i manuals de mecanitzat. No es llegeix ni es copia cap codi, text, icona, biblioteca d'eines ni postprocessador de cap fabricant, i els nous algorismes de trajectòria de l'eina s'escriuen a partir de literatura tècnica publicada. El protocol complet és a `AGENTS.md`.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
