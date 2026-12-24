+++
title = "Перестроение всех операций из агента"
description = "Перестройте все траектории программы через MCP за один шаг отмены."
weight = 4
+++

> **Работа не завершена.** Это предварительный вариант перевода, а не официальная документация. Настоящая документация находится по адресу <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Эта страница переведена машинным способом. Носитель языка её пока не проверял. Если она расходится с английской страницей, верна английская.

Агент, подключённый к [серверу MCP](@/guide/automate/mcp.md), может перестроить всю программу, как команда **Regenerate all** в приложении:

```
generate { "all": true }
```

- Все операции программы перестраиваются в порядке программы, независимо от того, актуальны они или нет.
- Весь вызов составляет один шаг отмены: один `undo` возвращает все прежние результаты.
- Отклонённая операция не останавливает вызов. В сообщении об ошибке называется каждая отклонённая операция, по одной на строку, а затем выводится `generated: A, B` с операциями, которые были построены.
- `all` нельзя задавать вместе с `name`. `all: false` равнозначно простому `generate`, который пропускает уже актуальные операции.

В режиме **Без окна** (`camcraft-cli mcp`) вызов выполняется фоновым обработчиком, по одной операции за раз, и ничего не записывает, пока не будет завершена последняя:

- Уведомление `notifications/cancelled` для этого вызова оставляет документ в прежнем состоянии.
- Правка или отмена во время выполнения вызова отбрасывает весь вызов (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Второй `generate` во время выполнения вызова отклоняется.

В режиме с подключением (`--connect`) вызов выполняется синхронно.

---

**Предложить изменение:** [исправить перевод](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ru%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ru&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) или [исправить английский текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ru%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ru&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
