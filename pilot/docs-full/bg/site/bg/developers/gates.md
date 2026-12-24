+++
title = "Тестови проверки"
description = "Три нива на проверка, изпълнявани локално с cargo xtask gate."
weight = 3
+++

> **Работата продължава.** Това е предварителна версия на превода, а не официалната документация. За истинската документация отидете на <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Тази страница е машинен превод. Все още не е проверена от носител на езика. Ако се различава от английската страница, вярна е английската.

Тестовете се изпълняват локално, на всяка операционна система, с една команда от crate пакета `xtask/` на работното пространство: `cargo xtask gate <tier>`. Нивата са три, така че една промяна никога не се бави с часове заради несвързани тестове. Отделен облекчен набор обслужва прегледа на кода.

| Ниво | Кога | Какво изпълнява | Целево време |
|---|---|---|---|
| `quick` | при всяка промяна | само тестовите изпълними файлове и тестовите функции, засегнати от разликите в кода, в debug режим | 5 минути или по-малко |
| `batch` | преди пакет от комити | всички тестови набори в debug режим без бавните, наборите за потребителския интерфейс и clippy | 20 минути или по-малко |
| `release` | при изготвяне на издание | всичко, включително пропусканите тежки набори в release режим | колкото е необходимо |

`cargo xtask gate light` изпълнява облекчените двойници на тежките тестове (по-малки тестови данни или съкратени набори) в release режим, по време на преглед и сливане.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Логовете се записват в `gate-logs/<tier>-<timestamp>/`. Скриптовете `scripts/gate.ps1` (PowerShell) и `scripts/gate.sh` (bash) са тънки обвивки, които препращат към `cargo xtask gate`. Самата команда `cargo xtask gate` е една и съща под Windows, macOS и Linux.

## Тествайте промяната, а не всичко

Една поправка се доказва с тестовете, които я фиксират, изпълнени един по един. Цял тестов набор се изпълнява само когато промяната засяга това, което наборът покрива; в заглавната част на всеки набор са изброени модулите, които той покрива (неговата карта за проверка), и `quick` избира наборите по тези карти.

## Къде се намират тестовете

- `crates/app/tests/`: тестове на приложението и на командите, с общи тестови данни в `tests/common/`.
- `crates/ui/tests/`: тестове на потребителския интерфейс, които стартират истинското приложение; изпълнявайте ги с работна директория `crates/ui`.
- Всеки друг crate има свои собствени тестове. Еталонните резултати за траектории и G-код се намират в `tests/golden/`.
- Тестовете, които отнемат повече от около минута в debug режим, са отбелязани с `#[ignore]` с посочен техен тежък набор и се изпълняват в нивото release.
- Пикселните снимки на потребителския интерфейс се изпълняват само в нивото release. Pull request никога не променя PNG на снимка; структурните тестове проверяват това, което пази всяка снимка, като текст, който е валиден на всяка операционна система.

## GitHub Actions

Минутите за Actions са ограничени с бюджет и pull request не стартира изпълнение сам. Всеки push към `main` изпълнява нивото batch на собствен runner (`post-merge.yml`). `release.yml` компилира и публикува издание (и този сайт) от таг `vX.Y.0`. Обикновено изпълнение, стартирано ръчно върху клон, компилира като проверка и не публикува нищо; изпълнение, стартирано ръчно върху таг `vX.Y.0`, публикува, както прави етапът за тагване на `cut.yml`. Изпълнение `site_only` от клон `site/*` внедрява сайта без издание. Работният поток за изготвяне на издание (`cut.yml`) и изпълнителят на тестове за pull request (`pr-test.yml`) се стартират ръчно и използват собствени runner машини.

---

**Предложете промяна:** [поправете превода](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28bg%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=bg&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) или [поправете английския текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28bg%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=bg&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
