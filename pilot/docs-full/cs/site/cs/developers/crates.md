+++
title = "Mapa crates"
description = "Crates pracovního prostoru a jejich vzájemné závislosti."
weight = 1
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

CamCraft je pracovní prostor Cargo. Každý crate má na starosti jednu oblast.

| Crate | Balíček | Úloha |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Sítě, řezání na vrstvy, 2D oblasti, oprava sítí |
| `crates/cl` | `camcraft-cl` | Proud pohybů s polohami nástroje (CL) |
| `crates/tools` | `camcraft-tools` | Knihovna nástrojů a pravidla nástrojů |
| `crates/motion` | `camcraft-motion` | Generátory drah nástroje: 2D, 3D, vrtání, víceosové obrábění, soustružení |
| `crates/sim` | `camcraft-sim` | Simulace polotovaru a verifikátor |
| `crates/simview` | `camcraft-simview` | Samostatný binární program `camcraft-sim`: `cl` provádí řezy podle souboru CLFile v kvádru polotovaru; `check` posuzuje 3osý soubor G-kódu vygenerovaný postprocesorem vůči souboru stroje, postprocesoru a polotovaru. Volba (feature) `window` přidává `camcraft-sim-window`, který tuto kontrolu zobrazuje vedle programu |
| `crates/post` | `camcraft-post` | Jádro postprocesorů `.cps` a samostatný binární program `post` |
| `crates/kernel` | `camcraft-kernel` | Rozhraní k jádru B-rep: tenký trait `Kernel` (primitiva, booleovské operace, ofset, přechodové plochy, měření) a srovnávací test, který porovnává kandidátní jádra |
| `crates/gcode` | `camcraft-gcode` | Parser G-kódu pro 3osé frézování (RS-274/NGC, ISO 6983) do drah nástroje CL |
| `crates/nclint` | `camcraft-nclint` | Kontroluje G-kód vygenerovaný postprocesorem podle pravidel dialektů řídicích systémů (data JSON s odkazy na příručky řídicích systémů); typované lint příkazy a binární program příkazového řádku `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Typy jednotlivých fází jednoho plánovače 2D drah (oblast, vodicí křivky, řízení zatížení, pořadí, propojení, nájezd a výjezd) a jejich pravidla |
| `crates/gpu` | `camcraft-gpu` | Rozhraní pro výpočty na GPU bez zobrazení: zásady výběru zařízení, zjišťování schopností, náhradní výpočet na CPU |
| `crates/i18n` | `camcraft-i18n` | Jazyky rozhraní: katalog, jeho parser a vyhledávací rozhraní `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Designový systém uživatelského prostředí: tokeny a soubory motivů, kontroly kontrastu, binární program `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Model dokumentu nad světem Flecs ECS, příkazy s funkcí zpět/znovu, operace, postprocesing, binární program `camcraft-cli` a jeho server MCP |
| `crates/ui` | `camcraft-ui` | Desktopové rozhraní v egui |
| `xtask` | `xtask` | Projektové nástroje: testovací brány, kroky balení a vydávání |

`assets/` obsahuje postprocesory (`assets/posts/*.cps`), definice strojů (`assets/machines/*.mch`), ikony uživatelského rozhraní, písma a motivy. `testdata/` obsahuje testovací modely.

## Vrstvení

Vrstvení je přísné: **ui → app → flecs**. Panely, ovládací prvky a dialogy uživatelského rozhraní nikdy nepřistupují přímo ke světu ECS; řadí příkazy do fronty a přímá volání Flecs provádějí jen příkazy a systémy aplikační vrstvy. Komponenty ECS se deklarují na jediném místě, v `crates/app/src/schema.rs`, a registrují se při spuštění pro každý binární program.

## Struktura kódu

- Zdrojové soubory mají nejvýše přibližně 400 řádků; rostoucí soubor se rozdělí podle hranice mezi jeho oblastmi. Skripty postprocesorů jsou výjimkou: soubor `.cps` je jeden skript, který jádro postprocesorů spouští celý.
- Každý modul začíná jednořádkovým komentářem o původu: co implementuje a podle kterého veřejného zdroje byl napsán.
- Žádné předpoklady závislé na platformě v jádru kódu: stejný zdrojový kód se sestaví ve Windows, Linuxu i macOS.

## Nikdy nespadnout, nikdy se nezaříznout do obrobku

První pravidlo projektu: výstup je správný, nebo se odmítne s diagnostickým hlášením. `unwrap()`, `expect()` a `panic!()` se mimo testy nepoužívají; chyby se ošetří nebo předají dál. Degenerovaný vstup (trojúhelníky s nulovou plochou, poškozené soubory STEP, nesmyslné tolerance) vede k čisté chybě, ne k pádu ani zamrznutí. Cokoli, co kontrola kolize nebo simulace označí za nebezpečné, zablokuje postprocesing.

## Metoda čisté místnosti

CamCraft znovu implementuje chování viditelné pro uživatele (typy operací, parametry, pracovní postup) podle veřejné dokumentace, norem G-kódu (RS-274, ISO 6983) a příruček obrábění. Žádný kód, texty, ikony, knihovny nástrojů ani postprocesory výrobců se nečtou ani nekopírují a nové algoritmy drah nástroje se píší podle publikované odborné literatury. Úplný postup je v `AGENTS.md`.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
