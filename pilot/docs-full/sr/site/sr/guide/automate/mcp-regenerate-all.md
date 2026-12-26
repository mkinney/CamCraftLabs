+++
title = "Поновно генерисање свега из агента"
description = "Поново изградите све путање алата у програму преко MCP, као један корак за поништавање."
weight = 4
+++

> **Рад је у току.** Ово је пробни приказ превода, а не званична документација. Праву документацију потражите на <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Ова страница је машински превод. Још је није проверио ниједан изворни говорник. Ако се разликује од енглеске странице, тачна је енглеска страница. Радионички термини на овом језику мање су поуздани од термина на другим језицима.

Агент повезан са [MCP сервером](@/guide/automate/mcp.md) може поново да изгради цео програм, као **Regenerate all** у апликацији:

```
generate { "all": true }
```

- Свака операција у програму поново се генерише редоследом из програма, била она ажурна или не.
- Цео позив је један корак за поништавање: један `undo` враћа све претходне резултате.
- Одбијена операција не зауставља позив. Грешка наводи сваку одбијену операцију, по једну у реду, а затим `generated: A, B` са операцијама које су генерисане.
- `all` се не може задати заједно са `name`. `all: false` је исто што и обично `generate`, које прескаче операције које су већ ажурне.

У режиму **без прозора** (`camcraft-cli mcp`) позив се извршава у позадинском процесу, једна по једна операција, и ништа не уписује док се не заврши последња:

- `notifications/cancelled` за тај позив оставља документ какав је био.
- Измена или поништавање док се позив извршава одбацује цео позив (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Друго `generate` се одбија док се позив извршава.

У режиму повезивања (`--connect`) позив се извршава синхроно.

---

**Предложите измену:** [исправите превод](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28sr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=sr&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) или [исправите енглески текст](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28sr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=sr&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
