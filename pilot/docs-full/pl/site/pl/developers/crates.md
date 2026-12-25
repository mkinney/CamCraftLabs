+++
title = "Mapa crate'ów"
description = "Crate'y przestrzeni roboczej i zależności między nimi."
weight = 1
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

CamCraft to przestrzeń robocza Cargo. Każdy crate odpowiada za jedno zagadnienie.

| Crate | Pakiet | Rola |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Siatki, cięcie na warstwy, obszary 2D, naprawa siatek |
| `crates/cl` | `camcraft-cl` | Strumień ruchów położenia narzędzia (CL, cutter location) |
| `crates/tools` | `camcraft-tools` | Biblioteka narzędzi i prawa narzędzi |
| `crates/motion` | `camcraft-motion` | Generatory torów narzędzia: 2D, 3D, wiercenie, obróbka wieloosiowa, toczenie |
| `crates/sim` | `camcraft-sim` | Symulacja półfabrykatu i weryfikator |
| `crates/simview` | `camcraft-simview` | Samodzielny program `camcraft-sim`: `cl` wykonuje przejścia z pliku CLFile w prostopadłościennym półfabrykacie; `check` ocenia wygenerowany przez postprocesor 3-osiowy plik G-code względem pliku maszyny, postprocesora i półfabrykatu. Funkcja `window` dodaje `camcraft-sim-window`, który pokazuje tę kontrolę obok programu |
| `crates/post` | `camcraft-post` | Silnik postprocesorów `.cps` i samodzielny program `post` |
| `crates/kernel` | `camcraft-kernel` | Warstwa styku z jądrem B-rep: cienki trait `Kernel` (prymitywy, operacje logiczne, odsunięcie, zaokrąglenia i przejścia, pomiary) oraz stanowisko testowe porównujące kandydujące silniki |
| `crates/gcode` | `camcraft-gcode` | Parser G-code dla frezowania 3-osiowego (RS-274/NGC, ISO 6983) na tory narzędzia CL |
| `crates/nclint` | `camcraft-nclint` | Sprawdza wygenerowany przez postprocesor G-code względem reguł dialektów sterowania (dane JSON z odwołaniami do instrukcji sterowania); typowane polecenia lint i program CLI `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Typy etapów jednego planera toru 2D (obszar, krzywe prowadzące, kontrola obciążenia, kolejność, łączenie, wejście i wyjście) oraz ich prawa |
| `crates/gpu` | `camcraft-gpu` | Warstwa styku dla obliczeń GPU bez wyświetlania: zasady wyboru urządzenia, wykrywanie możliwości, awaryjne przejście na CPU |
| `crates/i18n` | `camcraft-i18n` | Języki interfejsu: katalog, jego parser i warstwa styku wyszukiwania `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | System projektowy powłoki: tokeny i pliki motywów, kontrole kontrastu, program `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Model dokumentu w świecie Flecs ECS, polecenia z cofaniem i ponawianiem, operacje, postprocessing, program `camcraft-cli` i jego serwer MCP |
| `crates/ui` | `camcraft-ui` | Interfejs desktopowy w egui |
| `xtask` | `xtask` | Narzędzia projektu: bramki testowe, pakowanie i etapy wydawania |

`assets/` zawiera postprocesory (`assets/posts/*.cps`), definicje maszyn (`assets/machines/*.mch`), ikony interfejsu, czcionki i motywy. `testdata/` zawiera modele testowe.

## Podział na warstwy

Podział na warstwy jest ścisły: **ui → app → flecs**. Panele, widżety i okna dialogowe interfejsu nigdy nie sięgają bezpośrednio do świata ECS; umieszczają polecenia w kolejce, a surowe wywołania Flecs wykonują tylko polecenia i systemy warstwy app. Komponenty ECS są zadeklarowane w jednym miejscu, `crates/app/src/schema.rs`, i są rejestrowane w każdym programie przy uruchomieniu.

## Struktura kodu

- Pliki źródłowe mają mniej niż około 400 wierszy; rozrastający się plik jest dzielony wzdłuż granic zagadnień. Skrypty postprocesorów są z tego wyłączone: plik `.cps` to jeden skrypt, który silnik postprocesora uruchamia w całości.
- Każdy moduł zaczyna się od jednowierszowego komentarza o pochodzeniu: co implementuje i na podstawie którego publicznego źródła został napisany.
- Żadnych założeń zależnych od platformy w kodzie rdzenia: ten sam kod źródłowy buduje się w systemach Windows, Linux i macOS.

## Żadnych awarii, żadnych wcięć w detal

Pierwsza zasada projektu: wynik jest poprawny albo zostaje odrzucony z komunikatem diagnostycznym. `unwrap()`, `expect()` i `panic!()` nie są używane poza testami; błędy są obsługiwane lub przekazywane dalej. Zdegenerowane dane wejściowe (trójkąty o zerowym polu, uszkodzone pliki STEP, bezsensowne tolerancje) dają czytelny błąd, a nie awarię ani zawieszenie. Wszystko, co kontrola kolizji lub symulacja oznaczy jako niebezpieczne, blokuje postprocessing.

## Clean room (czysta implementacja)

CamCraft implementuje od nowa zachowanie widoczne dla użytkownika (typy operacji, parametry, przebieg pracy) na podstawie publicznej dokumentacji, norm G-code (RS-274, ISO 6983) i poradników obróbki skrawaniem. Nie czyta się ani nie kopiuje żadnego kodu, tekstów, ikon, bibliotek narzędzi ani postprocesorów producentów, a nowe algorytmy torów narzędzia są pisane na podstawie opublikowanej literatury technicznej. Pełny protokół znajduje się w `AGENTS.md`.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).
