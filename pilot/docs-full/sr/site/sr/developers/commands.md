+++
title = "Команде и опозив"
description = "Свака измена документа је команда која се може опозвати."
weight = 2
+++

> **Рад је у току.** Ово је пробни приказ превода, а не званична документација. Праву документацију потражите на <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Ова страница је машински превод. Још је није проверио ниједан изворни говорник. Ако се разликује од енглеске странице, тачна је енглеска страница. Радионички термини на овом језику мање су поуздани од термина на другим језицима.

## Све је команда

Измена документа никада није директан упис у поље из корисничког интерфејса. То је **команда**: вредност која зна како да се примени на ECS свет и како да се тачно поништи.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Историја (`History` у `crates/app/src/commands/mod.rs`) је линеарни стек извршених команди за опозив и понављање, и она је једини меродавни извор за то шта опозив (Ctrl+Z, Cmd+Z на macOS-у) и понављање (Ctrl+Y, Cmd+Y на macOS-у) могу да ураде. Извршавање нове команде празни стек за понављање. Историја такође памти дубину при последњем чувању, тако да опозив назад до сачуване тачке поново чини документ неизмењеним.

Примери: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Пролазно стање приказа (прелазак показивача, камера, прегледи при превлачењу, позиција репродукције симулације) ради у непосредном режиму (immediate mode) и не може се опозвати.

## Провера при креирању

Команда проверава свој улаз када се прави, а не када се извршава. Неисправно задат припремак, празно име стезања или измена која ништа не мења одбијају се уз `CommandError` која наводи о ком је проблему реч, тако да неисправан улаз никада не доспева у историју, а `apply` / `invert` су обични уписи који не могу да откажу на пола пута.

## Команде долазе са MCP алатом

`camcraft-cli mcp` покреће Model Context Protocol сервер који омогућава AI агенту да управља програмом CamCraft; његови алати (у `crates/app/src/mcp/`) позивају исте команде с могућношћу поништавања које користи и GUI. Како се покреће и користи описано је у [водичу за AI агенте (MCP)](@/guide/automate/mcp.md). Pull request који додаје команду доступну кориснику додаје и њен MCP алат или за то отвара накнадну пријаву (issue).

## Брисање ослобађа све

Брисање ентитета ослобађа сваки ресурс који је за њега везан, на пример кеширану путању алата и мреже заосталог материјала обрисане операције. Цурење ресурса сматра се критичном грешком.

---

**Предложите измену:** [исправите превод](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28sr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=sr&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) или [исправите енглески текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28sr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=sr&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
