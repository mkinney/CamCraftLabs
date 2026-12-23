+++
title = "Перегенерувати все з агента"
description = "Перебудуйте всі траєкторії інструмента програми через MCP як один крок скасування."
weight = 4
+++

> **Робота триває.** Це попередній перегляд перекладу, а не офіційна документація. Справжня документація — за адресою <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Ця сторінка — машинний переклад. Носій мови його ще не перевіряв. Якщо вона відрізняється від англійської сторінки, правильною є англійська.

Агент, підключений до [сервера MCP](@/guide/automate/mcp.md), може перебудувати всю програму, як команда **Regenerate all** у застосунку:

```
generate { "all": true }
```

- Кожна операція програми генерується заново в порядку програми, незалежно від того, актуальна вона чи ні.
- Увесь виклик — це один крок скасування: одна команда `undo` повертає всі попередні результати.
- Відхилена операція не зупиняє виклик. У повідомленні про помилку названо кожну відхилену операцію, по одній у рядку, а потім наведено `generated: A, B` з операціями, які було згенеровано.
- `all` не можна задавати разом із `name`. `all: false` — те саме, що звичайний `generate`, який пропускає вже актуальні операції.

У режимі **Headless** (`camcraft-cli mcp`) виклик виконується у фоновому робочому потоці, по одній операції, і нічого не записує, доки не буде завершено останню:

- `notifications/cancelled` для цього виклику залишає документ таким, яким він був.
- Редагування або скасування під час виконання відкидає весь виклик (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Другий `generate` під час виконання відхиляється.

У приєднаному режимі (`--connect`) виклик виконується синхронно.

---

**Запропонувати зміну:** [виправити переклад](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28uk%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=uk&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) або [виправити англійський текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28uk%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=uk&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
