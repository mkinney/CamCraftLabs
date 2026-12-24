+++
title = "Команди и отмяна"
description = "Всяка промяна в документа е команда, която може да се отмени."
weight = 2
+++

> **Работата продължава.** Това е предварителна версия на превода, а не официалната документация. За истинската документация отидете на <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Тази страница е машинен превод. Все още не е проверена от носител на езика. Ако се различава от английската страница, вярна е английската.

## Всичко е команда

Промяна в документа никога не е директен запис в поле от потребителския интерфейс. Тя е **команда**: стойност, която знае как да се приложи към ECS света и как да се обърне така, че резултатът да е точно обратният.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Историята (`History` в `crates/app/src/commands/mod.rs`) е линеен стек за отмяна и повторение на изпълнените команди и е единственият източник на истина за това какво могат да направят отмяната (Ctrl+Z, Cmd+Z в macOS) и повторението (Ctrl+Y, Cmd+Y в macOS). Изпълнението на нова команда изчиства стека за повторение. Историята следи и дълбочината при последното записване, така че при отмяна обратно до записаното състояние документът отново се счита за непроменен.

Примери: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Временното състояние на изгледа (посочване с мишката, камера, визуализации при влачене, позицията на възпроизвеждане на симулацията) е в незабавен режим (immediate mode) и не може да се отменя.

## Проверка при създаването

Командата проверява входните си данни при създаването си, а не при изпълнението. Неправилно зададена заготовка, празно име на настройка или промяна без никакъв ефект се отхвърля с `CommandError`, която назовава проблема, така че лоши входни данни никога не влизат в историята, а `apply` / `invert` са прости записи, които не могат да се провалят по средата.

## Командите се доставят с MCP инструмент

`camcraft-cli mcp` стартира Model Context Protocol сървър, който позволява на AI агент да управлява CamCraft; неговите инструменти (в `crates/app/src/mcp/`) извикват същите отменяеми команди, които използва графичният интерфейс. Как се стартира и използва, е описано в [ръководството за AI агенти (MCP)](@/guide/automate/mcp.md). Pull request, който добавя команда, достъпна за потребителя, добавя и нейния MCP инструмент или създава последваща задача за него.

## Изтриването освобождава всичко

Изтриването на обект (entity) освобождава всеки прикачен към него ресурс, например кешираните мрежи на траекторията и на остатъчния материал на изтрита операция. Изтичането на ресурси се третира като критичен бъг.

---

**Предложете промяна:** [поправете превода](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28bg%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=bg&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) или [поправете английския текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28bg%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=bg&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
