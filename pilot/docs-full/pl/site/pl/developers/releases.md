+++
title = "Wydania"
description = "Wersje, zgłoszenia (issues), pull requesty i przygotowanie wydania."
weight = 4
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

## Wersje

Numeracja wersji jest zgodna z wersjonowaniem semantycznym i wynika z commitów z zakresu wydania (Conventional Commits: `feat:`, `fix:`, `docs:` itd.). Zakres ten biegnie od poprzedniego tagu do punktu podziału i obejmuje dodatkowo poprawki skopiowane do wydania:

| Commity z zakresu wydania | Wydanie |
|---|---|
| zmiana niezgodna wstecz (`feat!:`, `fix!:` lub stopka `BREAKING CHANGE:`) | major (minor, dopóki numer major wynosi 0) |
| dowolny `feat` | minor |
| tylko `fix`, `perf` lub `refactor` | brak osobnego wydania; trafia do następnego wydania minor |
| tylko `docs`, `test`, `ci`, `build` lub `chore` | brak wydania |

Przygotowuje się tylko wydania minor i major, jako tagi `vX.Y.0`.

## Od zgłoszenia do main

Praca jest śledzona w postaci zgłoszeń GitHub (issues), wybieranych według priorytetu od `P1` do `P9`, najpierw niższe numery (`P1` niebezpieczny lub błędny wynik, awaria lub utrata danych; `P2` zepsuta gałąź `main` lub regresja bez obejścia; `P3` błędne działanie z obejściem; od `P4` do `P9` zaplanowane prace, ulepszenia, dopracowanie i pomysły na później), oraz ważonych według nakładu pracy (od `effort:low` do `effort:max`).

1. **Zarezerwuj** zgłoszenie komentarzem, zanim zaczniesz pisać kod.
2. **Utwórz gałąź** z najnowszej `main` (`issue/<N>-<short-name>`).
3. **Napraw** problem wraz z testem, który utrwala zmianę, i zapisz każdą podjętą decyzję w `docs/decisions/<N>-<slug>.md`.
4. **Przepuść przez bramkę** poleceniem `cargo xtask gate quick`.
5. **Otwórz roboczy pull request**, który opisuje, co się zmieniło, jak to przetestowano i czego nie sprawdzono, zawiera wiersz `Changelog:` i kończy się `Fixes #N` (lub `Refs #N` w przypadku pracy częściowej).
6. PR zostaje oznaczony jako gotowy, gdy przechodzi swoje bramki, a następnie jest **przeglądany** przez recenzenta, który go nie napisał. Gałąź `main` jest chroniona: każda zmiana trafia do niej przez pull request, wyłącznie za pomocą commitów scalających.

PR typu `fix`, `perf`, `refactor` lub `feat` jest scalany, gdy jego przegląd nie wykazuje uwag, także PR ze zmianą niezgodną wstecz. Niektóre zmiany czekają dodatkowo na opiekuna projektu, na przykład zmiana, która łagodzi którąś z reguł dla agentów, a także niektóre pull requesty z zewnątrz.

## Przygotowanie wydania

Przygotowanie wydania przebiega tak: podział, bramka, tag, scalenie z powrotem. W tym czasie scalanie do `main` trwa nadal.

1. **Lista wydania.** Opiekun projektu decyduje, które otwarte zgłoszenia i pull requesty obejmuje wydanie. Każdy pull request z listy, na który wydanie czeka, także ze zmianą niezgodną wstecz, jest najpierw scalany do `main`.
2. **Punkt podziału.** Gałąź `release/vX.Y.0` zaczyna się od jednego commita gałęzi `main`. Trafiają do niej commity wydania oraz kopie poprawek przeznaczonych do wydania. Commity wydania: `cargo xtask decisions --version X.Y.0` zbiera pliki decyzji w `RECOMMENDED.md`; powstają informacje o wydaniu, wiersze w `CHANGELOG.md`, manifest współautorów i wzorcowe zrzuty; następnie `cargo xtask release --version X.Y.0 --no-tag --skip-gate` zatwierdza podbicie wersji. Poprawka potrzebna w wydaniu jest najpierw scalana do `main`, a następnie kopiowana poleceniem `git cherry-pick -x`.
3. **Bramka wydania.** Workflow `cut.yml`, etap `gate`, uruchamia poziom bramki release na gałęzi wydania, na własnym runnerze.
4. **PR wydania** `chore(release): X.Y.0`, z gałęzi wydania do `main`. Przechodzi przegląd przed utworzeniem tagu i jest wstrzymywany, dopóki tag nie powstanie.
5. **Tag.** `cut.yml`, etap `tag`, nadaje tag `vX.Y.0` ostatniemu commitowi gałęzi wydania, który przeszedł bramkę, a tag `split/vX.Y.0` punktowi rozgałęzienia, po czym uruchamia `release.yml`. Ten workflow buduje pakiety wydania, publikuje wydanie na GitHubie wraz z jego plikami oraz buduje i publikuje tę witrynę z tego samego otagowanego drzewa.
6. **Scalenie z powrotem.** Po utworzeniu tagu pull request wydania jest scalany z `main` commitem scalającym.

Każde wydanie nadpisuje witrynę, więc zawsze dokumentuje ona najnowsze wydanie; starsze wersje pozostają na [stronie wydań](https://github.com/NeoTech/Camcraft/releases).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
