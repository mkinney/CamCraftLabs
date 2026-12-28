+++
title = "Karta över crates"
description = "Arbetsytans crates och hur de beror på varandra."
weight = 1
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

CamCraft är en Cargo-arbetsyta. Varje crate har ett enda ansvarsområde.

| Crate | Paket | Roll |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Gallernät, skivning, 2D-områden, reparation av gallernät |
| `crates/cl` | `camcraft-cl` | Strömmen av förflyttningar för skärverktygets läge (CL) |
| `crates/tools` | `camcraft-tools` | Verktygsbibliotek och verktygslagar |
| `crates/motion` | `camcraft-motion` | Generatorer för verktygsbanor: 2D, 3D, borrning, fleraxlig bearbetning, svarvning |
| `crates/sim` | `camcraft-sim` | Simulering av detaljämnet och verifieraren |
| `crates/simview` | `camcraft-simview` | Den fristående binärfilen `camcraft-sim`: `cl` skär en CLFile i ett rätblocksformat detaljämne; `check` bedömer en postad 3-axlig G-kodsfil mot en maskinfil, en postprocessor och detaljämnet. Funktionen `window` lägger till `camcraft-sim-window`, som visar den kontrollen bredvid programmet |
| `crates/post` | `camcraft-post` | Motorn för `.cps`-postprocessorer och den fristående binärfilen `post` |
| `crates/kernel` | `camcraft-kernel` | Gränsskiktet mot B-rep-kärnan: en tunn `Kernel`-trait (primitiver, booleska operationer, offset, övergångsytor, mätning) och testbänken som jämför möjliga motorer |
| `crates/gcode` | `camcraft-gcode` | Tolk som omvandlar G-kod för 3-axlig fräsning (RS-274/NGC, ISO 6983) till CL-verktygsbanor |
| `crates/nclint` | `camcraft-nclint` | Kontrollerar postad G-kod mot regler för styrsystemens dialekter (JSON-data som hänvisar till styrsystemens handböcker); typade lint-kommandon och CLI-binärfilen `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Stegtyperna i en planerare för en 2D-bana (område, styrkurvor, belastningsreglering, ordningsföljd, länkning, inkörning och utkörning) och deras lagar |
| `crates/gpu` | `camcraft-gpu` | Gränsskiktet för GPU-beräkningar utan grafiskt gränssnitt: enhetspolicy, avkänning av kapacitet, reservlösning på CPU |
| `crates/i18n` | `camcraft-i18n` | Gränssnittsspråk: katalogen, dess tolk och uppslagsgränsskiktet `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Skalets designsystem: tematokens och temafiler, kontrastkontroller, binärfilen `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Dokumentmodell på en Flecs ECS-värld, kommandon med ångra/gör om, operationer, postning, binärfilen `camcraft-cli` och dess MCP-server |
| `crates/ui` | `camcraft-ui` | Skrivbordsgränssnittet i egui |
| `xtask` | `xtask` | Projektverktyg: testgrindarna, paketerings- och releasestegen |

`assets/` innehåller postprocessorerna (`assets/posts/*.cps`), maskindefinitionerna (`assets/machines/*.mch`), ikoner för användargränssnittet, typsnitt och teman. `testdata/` innehåller testmodellerna.

## Skiktning

Skiktningen är strikt: **ui → app → flecs**. Paneler, widgetar och dialogrutor i användargränssnittet rör aldrig ECS-världen direkt; de köar kommandon, och endast kommandon och system i app-lagret gör råa Flecs-anrop. ECS-komponenterna deklareras på ett enda ställe, `crates/app/src/schema.rs`, och registreras för varje binärfil vid start.

## Kodens utformning

- Källfiler håller sig under cirka 400 rader; en fil som växer delas upp längs gränserna i dess domän. Postprocessorskript är undantagna: en `.cps`-fil är ett enda skript som postmotorn kör i sin helhet.
- Varje modul börjar med en ursprungskommentar på en rad: vad den implementerar och vilken offentlig källa den har skrivits utifrån.
- Inga plattformsspecifika antaganden i den centrala koden: samma källkod byggs på Windows, Linux och macOS.

## Krascha aldrig, skär aldrig in i detaljen

Projektets första regel: utdata är korrekta, eller så avvisas de med ett diagnostikmeddelande. `unwrap()`, `expect()` och `panic!()` används inte utanför tester; fel hanteras eller skickas vidare. Degenererade indata (trianglar med noll area, trasiga STEP-filer, orimliga toleranser) ger ett tydligt felmeddelande, inte en krasch eller en låsning. Allt som en kollisionskontroll eller simulering flaggar som osäkert stoppar postningen.

## Renrum

CamCraft återimplementerar det beteende som användaren ser (operationstyper, parametrar, arbetsflöde) utifrån offentlig dokumentation, G-kodsstandarder (RS-274, ISO 6983) och handböcker i skärande bearbetning. Ingen kod, text, ikoner, verktygsbibliotek eller postprocessorer från leverantörer läses eller kopieras, och nya algoritmer för verktygsbanor skrivs utifrån publicerad teknisk litteratur. Det fullständiga protokollet finns i `AGENTS.md`.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
