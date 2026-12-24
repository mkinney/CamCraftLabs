+++
title = "Bramki testowe"
description = "Trzy poziomy bramek, uruchamiane lokalnie poleceniem cargo xtask gate."
weight = 3
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Testy uruchamia się lokalnie, w dowolnym systemie operacyjnym, jednym poleceniem z crate'a `xtask/` przestrzeni roboczej: `cargo xtask gate <tier>`. Są trzy poziomy, więc zmiana nigdy nie jest wstrzymywana przez wielogodzinne niezwiązane z nią testy. Osobna lekka ścieżka służy do przeglądu kodu.

| Poziom | Kiedy | Co uruchamia | Cel czasowy |
|---|---|---|---|
| `quick` | każda zmiana | tylko pliki binarne testów i funkcje testowe, których dotyczy diff, w trybie debug | 5 minut lub mniej |
| `batch` | przed serią commitów | każdy zestaw testów debug z wyjątkiem wolnych, zestawy testów interfejsu i clippy | 20 minut lub mniej |
| `release` | przy przygotowywaniu wydania | wszystko, w tym pomijane ciężkie ścieżki w trybie release | tyle, ile potrzeba |

`cargo xtask gate light` uruchamia w trybie release lekkie odpowiedniki ciężkich testów (mniejsze dane testowe lub ograniczone zestawy), podczas przeglądu i scalania.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Logi trafiają do `gate-logs/<tier>-<timestamp>/`. Skrypty `scripts/gate.ps1` (PowerShell) i `scripts/gate.sh` (bash) to cienkie nakładki, które przekazują wywołanie do `cargo xtask gate`. Samo polecenie `cargo xtask gate` jest takie samo w systemach Windows, macOS i Linux.

## Testuj zmianę, nie wszystko

Poprawkę potwierdzają testy, które ją utrwalają, uruchamiane jeden po drugim. Cały zestaw testów uruchamia się tylko wtedy, gdy zmiana dotyczy tego, co ten zestaw obejmuje; nagłówek każdego zestawu wymienia moduły, które obejmuje (jego mapę bramek), a `quick` wybiera zestawy na podstawie tych map.

## Gdzie znajdują się testy

- `crates/app/tests/`: testy aplikacji i poleceń, ze wspólnymi danymi testowymi w `tests/common/`.
- `crates/ui/tests/`: testy interfejsu, które uruchamiają prawdziwą aplikację; uruchamiaj je z katalogiem roboczym `crates/ui`.
- Każdy z pozostałych crate'ów ma własne testy. Wzorcowe wyniki torów narzędzia i G-code znajdują się w `tests/golden/`.
- Testy, które w trybie debug trwają dłużej niż około minutę, są oznaczone `#[ignore]` z nazwą ich ciężkiej ścieżki i są uruchamiane na poziomie release.
- Testy zrzutów pikselowych interfejsu są uruchamiane tylko na poziomie release. Pull request nigdy nie zmienia zrzutu PNG; testy strukturalne sprawdzają to, czego pilnuje każdy zrzut, w postaci tekstu, który jest prawdziwy w każdym systemie operacyjnym.

## GitHub Actions

Minuty Actions są ograniczone budżetem, a pull request sam z siebie niczego nie uruchamia. Każdy push do `main` uruchamia poziom batch na własnym runnerze (`post-merge.yml`). `release.yml` buduje i publikuje wydanie (oraz tę witrynę) z tagu `vX.Y.0`. Zwykłe uruchomienie wystartowane ręcznie na gałęzi buduje w ramach sprawdzenia i niczego nie publikuje; uruchomienie wystartowane ręcznie na tagu `vX.Y.0` publikuje, tak jak robi to etap tag w `cut.yml`. Uruchomienie `site_only` z gałęzi `site/*` wdraża witrynę bez wydania. Workflow przygotowania wydania (`cut.yml`) i runner testów pull requestów (`pr-test.yml`) są uruchamiane ręcznie i korzystają z własnych runnerów.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
