+++
title = "Команды и отмена действий"
description = "Каждое изменение документа — это команда, которую можно отменить."
weight = 2
+++

> **Работа не завершена.** Это предварительный вариант перевода, а не официальная документация. Настоящая документация находится по адресу <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Эта страница переведена машинным способом. Носитель языка её пока не проверял. Если она расходится с английской страницей, верна английская.

## Всё является командой

Изменение документа никогда не выполняется прямой записью в поле из UI. Это **команда**: значение, которое умеет применять себя к миру ECS и точно себя обращать.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

История (`History` в `crates/app/src/commands/mod.rs`) — это линейный стек отмены и повтора выполненных команд, и именно она является единственным источником истины о том, что могут сделать отмена (Ctrl+Z, Cmd+Z в macOS) и повтор (Ctrl+Y, Cmd+Y в macOS). Выполнение новой команды очищает стек повтора. История также отслеживает глубину на момент последнего сохранения, поэтому отмена действий до сохранённого состояния снова делает документ неизменённым.

Примеры: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Временное состояние вида (наведение курсора, камера, предпросмотр при перетаскивании, позиция воспроизведения симуляции) работает в режиме immediate mode и не подлежит отмене.

## Проверка при создании

Команда проверяет свои входные данные при создании, а не при выполнении. Некорректная заготовка, пустое имя установа или изменение, которое ничего не меняет, отклоняются с ошибкой `CommandError`, в которой названа проблема, поэтому неверные данные никогда не попадают в историю, а `apply` / `invert` — это простые операции записи, которые не могут прерваться ошибкой на полпути.

## Команды поставляются с инструментом MCP

`camcraft-cli mcp` запускает сервер Model Context Protocol, который позволяет ИИ-агенту управлять CamCraft; его инструменты (в `crates/app/src/mcp/`) вызывают те же отменяемые команды, что и графический интерфейс. Как запускать и использовать сервер, описано в [руководстве по ИИ-агентам (MCP)](@/guide/automate/mcp.md). Pull request, добавляющий команду, доступную пользователю, добавляет и соответствующий инструмент MCP или заводит для него отдельную задачу (issue) на доработку.

## Удаление освобождает всё

Удаление сущности освобождает все связанные с ней ресурсы, например кэшированную траекторию и сетки остаточного материала удалённой операции. Утечка считается критической ошибкой.

---

**Предложить изменение:** [исправить перевод](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28ru%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ru&commit=41717ed7a4a3faea54854d6e4b8d6e8b4a468dc1) или [исправить английский текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28ru%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ru&commit=41717ed7a4a3faea54854d6e4b8d6e8b4a468dc1).
