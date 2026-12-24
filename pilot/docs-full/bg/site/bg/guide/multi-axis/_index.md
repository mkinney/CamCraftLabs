+++
title = "Многоосна обработка"
description = "Индексирана и едновременна многоосна обработка: какво прави CamCraft за всеки вид, как се настройва и какво се проверява."
sort_by = "weight"
weight = 5
+++

> **Работата продължава.** Това е предварителна версия на превода, а не официалната документация. За истинската документация отидете на <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Тази страница е машинен превод. Все още не е проверена от носител на езика. Ако се различава от английската страница, вярна е английската.

Многоосната обработка добавя въртящи оси към трите линейни. Този раздел обхваща четирите вида многоосна обработка, какво прави CamCraft за всеки от тях, какво настройвате вие и какво проверява CamCraft, преди дадена програма да се постпроцесира. Той описва програмата в `main` и казва ясно къде дадена възможност още не съществува.

| Вид | Въртящите оси | Как го нарича CamCraft | Страница |
|---|---|---|---|
| 4-осна индексирана (3+1) | Една въртяща ос се завърта на фиксиран ъгъл, след това 3-осно рязане | Наклонена равнина (3+2) само с ъгъла A | [Индексирана обработка](@/guide/multi-axis/indexed.md) |
| 5-осна индексирана (3+2) | Две въртящи оси държат фиксирана ориентация, след това 3-осно рязане | Наклонена равнина (3+2) с A и B | [Индексирана обработка](@/guide/multi-axis/indexed.md) |
| 4-осна непрекъсната | Една въртяща ос се върти по време на рязането | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Непрекъсната 4-осна обработка](@/guide/multi-axis/continuous-4-axis.md) |
| 5-осна едновременна | Всички оси се движат заедно | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Едновременна 5-осна обработка](@/guide/multi-axis/simultaneous-5-axis.md) |

Прочетете първо [Машини, кинематика и TCP](@/guide/multi-axis/machines-and-tcp.md): кой машинен файл монтирате определя какво е позволено, а постпроцесорът, който изберете, определя дали наклонените движения изобщо се постпроцесират. Списъкът с [проверки](@/guide/multi-axis/checks.md) казва какво се отхвърля и за какво има само предупреждение.

## Машини, които се доставят с въртяща ос

От машинните файлове в `assets/machines/` шест задават въртяща ос. Всяка друга доставяна машина е 3-осна (или струг).

| Машинен файл | Въртящи оси | Бележки |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + въртяща маса) | A около X, ход от -360000 до 360000 градуса, без `nose_to_axis` | Маса A. Работи в двойка с `doosan-dnm.cps`. Каталогът не дава стойност за разстоянието от носа на шпиндела до оста, затова всяка операция отказва, докато настройката не зададе своя стойност (`SetSetupNoseToAxis`). Обикновената 3-осна машина е `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A около X, без зададено ограничение на хода по A, `nose_to_axis` 10.6 инча | Маса A. Работи в двойка с `tormach.cps`, който индексира A и извежда A, която се върти в рамките на операция (`G93`). Файлът задава скорост по A от 360 градуса в минута. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A около X (`table_rh`), без зададено ограничение на хода по A, `nose_to_axis` 457.6 mm | Маса A. Работи в двойка с `haas.cps`, който индексира A и извежда A, която се върти в рамките на операция (`G93`). Файлът задава скорост по A от 4500 градуса в минута. Обикновената 3-осна машина е `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5-осна с накланяща се глава) | A около X и B около Y, всяка от -120 до 120 градуса, носещи главата | Наклоняване тип глава-глава. 5-осната машина в комплекта. |
| `ac-trunnion-mach4.mch` (5-осна с AC люлка (Mach4, пример)) | A около X, от -120 до 30 градуса, носеща C около Z, от -720 до 720 градуса | Люлка тип маса-маса за `mach4.cps`, без управление на върха на инструмента. Пример: всяко число е измислено, затова заменете ходовете, центъра на въртене на A и отместването на C с измерените стойности за вашата машина. |
| `millturn.mch` (многофункционална 5-осна) | C около Z, от -360 до 360 градуса | Фрезостругова машина (задвижвани инструменти); оста C не накланя нищо. |

За да добавите въртяща ос към свой машинен файл, следвайте [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): задайте въртящия елемент с неговата посока `axis`, неговия `travel` в градуси и (за маса, която върти детайла) неговия `nose_to_axis`.

## Свързани страници

- Пълна индексирана задача на Tormach 770MX и microARC 4, от модела до постпроцесираната програма, има в [Вашият първи 4-осен детайл](@/guide/getting-started/first-4axis-part.md).
- Непрекъсната задача на същата машина, от модела до постпроцесираната програма и пускане във въздуха, има в [Вашата първа непрекъсната 4-осна програма](@/guide/getting-started/first-continuous-4axis-part.md).
- Справочникът по отделни операции за многоосните операции е в [Многоосни операции](@/guide/multi-axis/operations-multiaxis.md).
- Какво означава всеки тип машина за настройките и операциите е описано в [Типове машини](@/guide/check-and-post/machines.md).
- Ако постпроцесирането бъде отказано, вижте [Разчитане на отказ](@/guide/reference/refusals.md).

---

**Предложете промяна:** [поправете превода](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28bg%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=bg&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) или [поправете английския текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28bg%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=bg&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
