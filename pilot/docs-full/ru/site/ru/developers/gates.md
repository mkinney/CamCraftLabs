+++
title = "Тестовые проверки"
description = "Три уровня проверок, запускаемых локально командой cargo xtask gate."
weight = 3
+++

> **Работа не завершена.** Это предварительный вариант перевода, а не официальная документация. Настоящая документация находится по адресу <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Эта страница переведена машинным способом. Носитель языка её пока не проверял. Если она расходится с английской страницей, верна английская.

Тесты запускаются локально, в любой ОС, одной командой из крейта `xtask/` рабочего пространства: `cargo xtask gate <tier>`. Уровней три, поэтому изменение никогда не задерживается из-за многочасовых тестов, не имеющих к нему отношения. Отдельная облегчённая дорожка предназначена для ревью.

| Уровень | Когда | Что запускается | Целевое время |
|---|---|---|---|
| `quick` | при каждом изменении | только тестовые исполняемые файлы и тестовые функции, которых касается diff, в отладочной сборке | 5 минут или меньше |
| `batch` | перед пакетом коммитов | все отладочные наборы тестов, кроме медленных, наборы тестов интерфейса и clippy | 20 минут или меньше |
| `release` | при выпуске релиза | всё, включая пропускаемые тяжёлые дорожки в релизной сборке | столько, сколько потребуется |

`cargo xtask gate light` запускает облегчённые аналоги тяжёлых тестов (с меньшими тестовыми данными или сокращёнными наборами) в релизной сборке — во время ревью и слияния.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Журналы записываются в `gate-logs/<tier>-<timestamp>/`. Скрипты `scripts/gate.ps1` (PowerShell) и `scripts/gate.sh` (bash) — это тонкие обёртки, которые передают вызов в `cargo xtask gate`. Сама команда `cargo xtask gate` одинакова в Windows, macOS и Linux.

## Тестируйте изменение, а не всё подряд

Исправление подтверждается тестами, которые его фиксируют, запускаемыми по одному. Весь набор тестов запускается только тогда, когда изменение затрагивает то, что этот набор покрывает; в заголовке каждого набора перечислены покрываемые им модули (его карта проверок), и `quick` выбирает наборы по этим картам.

## Где находятся тесты

- `crates/app/tests/`: тесты приложения и команд, общие тестовые данные — в `tests/common/`.
- `crates/ui/tests/`: тесты интерфейса, которые запускают настоящее приложение; запускайте их из рабочего каталога `crates/ui`.
- Каждый из остальных крейтов содержит собственные тесты. Эталонные результаты (траектории и G-код) находятся в `tests/golden/`.
- Тесты, которые в отладочной сборке выполняются дольше примерно минуты, помечены `#[ignore]` с указанием их тяжёлой дорожки и запускаются на релизном уровне.
- Попиксельные снимки интерфейса проверяются только на релизном уровне. Pull request никогда не изменяет PNG-файл снимка; структурные тесты проверяют то, что защищает каждый снимок, в виде текста, верного в любой ОС.

## GitHub Actions

Минуты Actions расходуются в пределах бюджета, и pull request сам по себе не начинает ни одного запуска. Каждый push в `main` запускает пакетный уровень проверок на собственном раннере (`post-merge.yml`). `release.yml` собирает и публикует релиз (и этот сайт) по тегу `vX.Y.0`. Обычный запуск, начатый вручную на ветке, выполняет сборку для проверки и ничего не публикует; запуск, начатый вручную на теге `vX.Y.0`, публикует, как это делает этап тега в `cut.yml`. Запуск `site_only` из ветки `site/*` развёртывает сайт без релиза. Workflow выпуска релиза (`cut.yml`) и средство запуска тестов для pull request (`pr-test.yml`) запускаются вручную и используют собственные раннеры.

---

**Предложить изменение:** [исправить перевод](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28ru%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ru&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) или [исправить английский текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28ru%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ru&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
