+++
title = "Тестові шлюзи"
description = "Три рівні шлюзів, які запускаються локально командою cargo xtask gate."
weight = 3
+++

> **Робота триває.** Це попередній перегляд перекладу, а не офіційна документація. Справжня документація — за адресою <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Ця сторінка — машинний переклад. Носій мови його ще не перевіряв. Якщо вона відрізняється від англійської сторінки, правильною є англійська.

Тести запускаються локально, в будь-якій ОС, однією командою з крейта `xtask/` робочого простору: `cargo xtask gate <tier>`. Є три рівні, тому зміну ніколи не затримують години непов’язаних тестів. Для рецензування є окремий полегшений прогін.

| Рівень | Коли | Що запускає | Цільовий час |
|---|---|---|---|
| `quick` | кожна зміна | лише тестові виконувані файли та тестові функції, яких торкається diff, у режимі debug | 5 хвилин або менше |
| `batch` | перед пакетом комітів | усі набори тестів у режимі debug, крім повільних, набори тестів інтерфейсу та clippy | 20 хвилин або менше |
| `release` | під час формування релізу | усе, включно з пропущеними за замовчуванням важкими прогонами в режимі release | стільки, скільки потрібно |

`cargo xtask gate light` запускає полегшені двійники важких тестів (менші тестові дані або скорочені набори) в режимі release під час рецензування та злиття.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Журнали записуються в `gate-logs/<tier>-<timestamp>/`. Скрипти `scripts/gate.ps1` (PowerShell) і `scripts/gate.sh` (bash) є тонкими обгортками, які передають виклик до `cargo xtask gate`. Сама команда `cargo xtask gate` однакова у Windows, macOS і Linux.

## Тестуйте зміну, а не все

Виправлення підтверджується тестами, які його закріплюють, запущеними по одному. Увесь набір тестів запускається лише тоді, коли зміна торкається того, що цей набір покриває; у заголовку кожного набору названо модулі, які він покриває (його карта шлюзу), а `quick` вибирає набори за цими картами.

## Де розміщені тести

- `crates/app/tests/`: тести застосунку та команд зі спільними тестовими даними в `tests/common/`.
- `crates/ui/tests/`: тести інтерфейсу, які запускають справжній застосунок; запускайте їх із робочим каталогом `crates/ui`.
- Кожен інший крейт містить власні тести. Еталонні вихідні траєкторії інструмента та G-код лежать у `tests/golden/`.
- Тести, які в режимі debug тривають понад приблизно хвилину, позначено `#[ignore]` із зазначенням їхнього важкого прогону, і вони виконуються на рівні release.
- Піксельні знімки інтерфейсу виконуються лише на рівні release. Пул-реквест ніколи не змінює PNG-файл знімка; структурні тести перевіряють те, що охороняє кожен знімок, у вигляді тексту, який справджується в кожній ОС.

## GitHub Actions

Хвилини Actions обмежені бюджетом, і пул-реквест сам по собі не запускає жодного прогону. Кожен push у `main` запускає рівень batch на власному ранері (`post-merge.yml`). `release.yml` збирає та публікує реліз (і цей сайт) за тегом `vX.Y.0`. Звичайний прогін, запущений вручну на гілці, виконує збирання як перевірку й нічого не публікує; прогін, запущений вручну на тезі `vX.Y.0`, публікує, як це робить етап тегування `cut.yml`. Прогін `site_only` з гілки `site/*` розгортає сайт без релізу. Робочий процес формування релізу (`cut.yml`) і засіб запуску тестів пул-реквестів (`pr-test.yml`) запускаються вручну та використовують власні ранери.

---

**Запропонувати зміну:** [виправити переклад](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28uk%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=uk&commit=c39e07785e426121553c175251da5c02a643dd0c) або [виправити англійський текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28uk%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=uk&commit=c39e07785e426121553c175251da5c02a643dd0c).
