+++
title = "Oversikt over crates"
description = "Cratene i arbeidsområdet og hvordan de avhenger av hverandre."
weight = 1
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

CamCraft er et Cargo-arbeidsområde. Hver crate har ett ansvarsområde.

| Crate | Pakke | Rolle |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Gitternett, oppdeling i lag, 2D-områder, reparasjon av gitternett |
| `crates/cl` | `camcraft-cl` | Strømmen av bevegelser med verktøyposisjoner (cutter location, CL) |
| `crates/tools` | `camcraft-tools` | Verktøybibliotek og verktøylover |
| `crates/motion` | `camcraft-motion` | Generatorer for verktøybaner: 2D, 3D, boring, flerakse, dreiing |
| `crates/sim` | `camcraft-sim` | Emnesimulering og verifikatoren |
| `crates/simview` | `camcraft-simview` | Den frittstående binærfilen `camcraft-sim`: `cl` skjærer en CLFile i en emneboks; `check` vurderer en postprosessert 3-akse G-kodefil mot en maskinfil, en postprosessor og emnet. Funksjonen `window` legger til `camcraft-sim-window`, som viser den kontrollen ved siden av programmet |
| `crates/post` | `camcraft-post` | Postprosessormotoren for `.cps` og den frittstående binærfilen `post` |
| `crates/kernel` | `camcraft-kernel` | Grensesnittet mot B-rep-kjernen: en tynn `Kernel`-trait (primitiver, boolske operasjoner, forskyvning, avrundinger, måling) og testbenken som sammenligner kandidatmotorer |
| `crates/gcode` | `camcraft-gcode` | Parser for G-kode for 3-akse fresing (RS-274/NGC, ISO 6983) til CL-verktøybaner |
| `crates/nclint` | `camcraft-nclint` | Kontrollerer postprosessert G-kode mot reglene for styringens dialekt (JSON-data som henviser til styringshåndbøkene); typede lint-kommandoer og CLI-binærfilen `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Trinntypene i én 2D-baneplanlegger (område, ledekurver, belastningsregulering, rekkefølge, forbindelse, innkjøring og utkjøring) og lovene for dem |
| `crates/gpu` | `camcraft-gpu` | Grensesnittet for GPU-beregning uten skjerm: enhetspolicy, undersøkelse av egenskaper, reserveløsning på CPU |
| `crates/i18n` | `camcraft-i18n` | Grensesnittspråk: katalogen, parseren for den og oppslagspunktet `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Designsystemet for skallet: temavariabler og temafiler, kontrastkontroller, binærfilen `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Dokumentmodell i en Flecs ECS-verden, kommandoer med angre/gjør om, operasjoner, postprosessering, binærfilen `camcraft-cli` og MCP-serveren i den |
| `crates/ui` | `camcraft-ui` | Skrivebordsgrensesnittet i egui |
| `xtask` | `xtask` | Prosjektverktøy: testportene, pakking og utgivelsestrinn |

`assets/` inneholder postprosessorene (`assets/posts/*.cps`), maskindefinisjoner (`assets/machines/*.mch`), ikoner, skrifter og temaer for brukergrensesnittet. `testdata/` inneholder testmodellene.

## Lagdeling

Lagdelingen er streng: **ui → app → flecs**. Paneler, kontrollelementer og dialogbokser i brukergrensesnittet berører aldri ECS-verdenen direkte; de legger kommandoer i kø, og bare kommandoer og systemer i app-laget gjør rå Flecs-kall. ECS-komponentene deklareres på ett sted, `crates/app/src/schema.rs`, og registreres for hver binærfil ved oppstart.

## Kodens form

- Kildefilene holdes under omtrent 400 linjer; en fil som vokser, deles opp langs skillet mellom fagområdene i den. Postprosessorskript er unntatt: en `.cps`-fil er ett skript som postprosessormotoren kjører i sin helhet.
- Hver modul begynner med en opphavskommentar på én linje: hva den implementerer, og hvilken offentlig kilde den er skrevet ut fra.
- Ingen plattformspesifikke antakelser i kjernekoden: den samme kildekoden bygger på Windows, Linux og macOS.

## Aldri krasje, aldri skjære inn i delen

Prosjektets første regel: utdataene er riktige, eller så avvises de med en diagnosemelding. `unwrap()`, `expect()` og `panic!()` brukes ikke utenfor tester; feil håndteres eller sendes videre. Degenererte inndata (trekanter med null areal, ødelagte STEP-filer, meningsløse toleranser) gir en ryddig feilmelding, ikke en krasj eller en heng. Alt som en kollisjonskontroll eller simulering flagger som utrygt, blokkerer postprosesseringen.

## Rent rom

CamCraft implementerer brukersynlig oppførsel (operasjonstyper, parametere, arbeidsflyt) på nytt ut fra offentlig dokumentasjon, G-kodestandarder (RS-274, ISO 6983) og håndbøker i maskinering. Ingen kode, tekst, ikoner, verktøybiblioteker eller postprosessorer fra leverandører leses eller kopieres, og nye algoritmer for verktøybaner skrives ut fra publisert faglitteratur. Hele protokollen står i `AGENTS.md`.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
