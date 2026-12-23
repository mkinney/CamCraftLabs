+++
title = "Команди та скасування"
description = "Кожна зміна документа – це команда, яку можна скасувати."
weight = 2
+++

> **Робота триває.** Це попередній перегляд перекладу, а не офіційна документація. Справжня документація — за адресою <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Ця сторінка — машинний переклад. Носій мови його ще не перевіряв. Якщо вона відрізняється від англійської сторінки, правильною є англійська.

## Усе є командою

Зміна документа ніколи не є прямим записом у поле з UI. Це **команда**: значення, яке знає, як застосувати себе до світу ECS і як точно обернути власну дію.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Історія (`History` у `crates/app/src/commands/mod.rs`) – це лінійний стек скасування/повторення виконаних команд, і вона є єдиним джерелом істини щодо того, що можуть зробити скасування (Ctrl+Z, Cmd+Z на macOS) та повторення (Ctrl+Y, Cmd+Y на macOS). Виконання нової команди очищує стек повторення. Історія також відстежує глибину на момент останнього збереження, тому після скасування дій назад до точки збереження документ знову вважається незміненим.

Приклади: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Тимчасовий стан вигляду (наведення курсора, камера, попередній перегляд перетягування, позиція відтворення симуляції) працює в безпосередньому режимі (immediate mode) і не підлягає скасуванню.

## Перевірка під час створення

Команда перевіряє свої вхідні дані під час створення, а не під час виконання. Некоректна заготовка, порожня назва установа або зміна, яка нічого не змінює, відхиляється з помилкою `CommandError`, що називає проблему, тому хибні дані ніколи не потрапляють в історію, а `apply` / `invert` є простими записами, які не можуть зазнати невдачі на півдорозі.

## Команди постачаються з інструментом MCP

`camcraft-cli mcp` запускає сервер Model Context Protocol, який дає змогу ШІ-агенту керувати CamCraft; його інструменти (у `crates/app/src/mcp/`) викликають ті самі команди з можливістю скасування, які використовує графічний інтерфейс. Як запустити його та користуватися ним, описано в [посібнику з ШІ-агентів (MCP)](@/guide/automate/mcp.md). Пул-реквест, який додає команду для користувача, також додає відповідний інструмент MCP або створює для нього подальшу задачу.

## Видалення звільняє все

Видалення сутності звільняє всі прив’язані до неї ресурси, наприклад кешовані сітки траєкторії інструмента та залишкового матеріалу видаленої операції. Витік ресурсів вважається критичною помилкою.

---

**Запропонувати зміну:** [виправити переклад](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28uk%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=uk&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) або [виправити англійський текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28uk%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=uk&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
