+++
title = "Повторно генериране на всичко от агент"
description = "Изградете наново всяка траектория на инструмента в програмата чрез MCP като една стъпка за отмяна."
weight = 4
+++

> **Работата продължава.** Това е предварителна версия на превода, а не официалната документация. За истинската документация отидете на <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Тази страница е машинен превод. Все още не е проверена от носител на езика. Ако се различава от английската страница, вярна е английската.

Агент, свързан към [MCP сървъра](@/guide/automate/mcp.md), може да изгради наново цялата програма, както **Regenerate all** в приложението:

```
generate { "all": true }
```

- Всяка операция от програмата се генерира наново по реда в програмата, независимо дали е актуална или не.
- Цялото извикване е една стъпка за отмяна: едно `undo` връща всички предишни резултати.
- Отхвърлена операция не спира извикването. Грешката посочва всяка отхвърлена операция, по една на ред, а след това `generated: A, B` с операциите, които са генерирани.
- `all` не може да се задава заедно с `name`. `all: false` е същото като обикновено `generate`, което пропуска операциите, които вече са актуални.

В режим **Без интерфейс** (`camcraft-cli mcp`) извикването се изпълнява във фоновия работен процес, по една операция наведнъж, и не записва нищо, докато не приключи последната:

- `notifications/cancelled` за извикването оставя документа такъв, какъвто е бил.
- Редакция или отмяна, докато то се изпълнява, отхвърля цялото извикване (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Второ `generate` се отхвърля, докато то се изпълнява.

В свързания режим (`--connect`) извикването се изпълнява синхронно.

---

**Предложете промяна:** [поправете превода](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28bg%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=bg&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062) или [поправете английския текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28bg%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=bg&commit=2a9f5cb0f731be03da2670b3dbdc9f84cbf27062).
