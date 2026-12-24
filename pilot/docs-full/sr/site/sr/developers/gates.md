+++
title = "Тестне капије"
description = "Три нивоа капија, који се покрећу локално помоћу cargo xtask gate."
weight = 3
+++

> **Рад је у току.** Ово је пробни приказ превода, а не званична документација. Праву документацију потражите на <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Ова страница је машински превод. Још је није проверио ниједан изворни говорник. Ако се разликује од енглеске странице, тачна је енглеска страница. Радионички термини на овом језику мање су поуздани од термина на другим језицима.

Тестови се покрећу локално, на било ком оперативном систему, једном командом из крејта `xtask/` у радном простору: `cargo xtask gate <tier>`. Постоје три нивоа, тако да измену никада не задржавају сати неповезаних тестова. Посебан лаки ток служи за преглед кода.

| Ниво | Када | Шта покреће | Циљ |
|---|---|---|---|
| `quick` | свака измена | само тестни извршни програми и тест функције које diff дотиче, у debug режиму | 5 минута или мање |
| `batch` | пре групе комитова | сви debug скупови тестова осим спорих, UI скупови и clippy | 20 минута или мање |
| `release` | при издвајању издања | све, укључујући игнорисане тешке токове у release режиму | колико год је потребно |

`cargo xtask gate light` покреће лаке парњаке тешких тестова (мањи тестни подаци или смањени скупови) у release режиму, у време прегледа и спајања.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Дневници се уписују у `gate-logs/<tier>-<timestamp>/`. Скрипте `scripts/gate.ps1` (PowerShell) и `scripts/gate.sh` (bash) су танки омотачи који прослеђују позив команди `cargo xtask gate`. Сама команда `cargo xtask gate` иста је на системима Windows, macOS и Linux.

## Тестирајте измену, а не све

Исправка се доказује тестовима који је фиксирају, покренутим један по један. Цео скуп тестова покреће се само када измена дотиче оно што тај скуп покрива; заглавље сваког скупа наводи модуле које покрива (његову мапу капија), а `quick` бира скупове из тих мапа.

## Где се налазе тестови

- `crates/app/tests/`: тестови апликације и команди, са заједничким тестним подацима у `tests/common/`.
- `crates/ui/tests/`: UI тестови који покрећу праву апликацију; покрећите их са радним директоријумом `crates/ui`.
- Сваки од осталих крејтова садржи своје тестове. Референтни (golden) излази путања алата и G-code налазе се у `tests/golden/`.
- Тестови који у debug режиму трају дуже од отприлике минута означени су са `#[ignore]` уз назив свог тешког тока и покрећу се на release нивоу.
- UI снимци на нивоу пиксела покрећу се само на release нивоу. Pull request никада не мења PNG снимка; структурни тестови проверавају оно што сваки снимак чува, у облику текста који важи на сваком оперативном систему.

## GitHub Actions

Минути за Actions ограничени су буџетом, а pull request сам по себи не покреће ниједно извршавање. Сваки push на `main` покреће batch ниво на сопственом runner-у (`post-merge.yml`). `release.yml` гради и објављује издање (и овај сајт) из тага `vX.Y.0`. Обично извршавање покренуто ручно на грани само гради ради провере и ништа не објављује; извршавање покренуто ручно на тагу `vX.Y.0` објављује, као што то ради фаза tag у `cut.yml`. Извршавање `site_only` из гране `site/*` поставља сајт без издања. Радни ток за издвајање издања (`cut.yml`) и покретач тестова за pull request (`pr-test.yml`) покрећу се ручно и користе сопствене runner-е.

---

**Предложите измену:** [исправите превод](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28sr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=sr&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) или [исправите енглески текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28sr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=sr&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
