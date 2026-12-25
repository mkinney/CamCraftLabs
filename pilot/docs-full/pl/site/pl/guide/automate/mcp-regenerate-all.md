+++
title = "Regenerowanie wszystkiego przez agenta"
description = "Przebuduj wszystkie ścieżki narzędzia programu przez MCP jako jeden krok cofania."
weight = 4
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Agent połączony z [serwerem MCP](@/guide/automate/mcp.md) może przebudować cały program, tak jak **Regenerate all** w aplikacji:

```
generate { "all": true }
```

- Każda operacja programu jest regenerowana w kolejności programu, niezależnie od tego, czy jest aktualna.
- Całe wywołanie to jeden krok cofania: jedno `undo` przywraca wszystkie wcześniejsze wyniki.
- Odrzucona operacja nie zatrzymuje wywołania. Błąd wymienia każdą odrzuconą operację, po jednej w wierszu, a następnie `generated: A, B` z operacjami, które zostały wygenerowane.
- `all` nie można podać razem z `name`. `all: false` działa tak samo jak zwykłe `generate`, które pomija operacje już aktualne.

W trybie **Headless** (`camcraft-cli mcp`) wywołanie jest wykonywane przez proces roboczy w tle, po jednej operacji naraz, i niczego nie zapisuje, dopóki nie zostanie ukończona ostatnia:

- `notifications/cancelled` dla tego wywołania pozostawia dokument bez zmian.
- Edycja lub cofnięcie podczas jego działania odrzuca całe wywołanie (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Drugie `generate` jest odrzucane, dopóki wywołanie trwa.

W trybie podłączonym (`--connect`) wywołanie jest wykonywane synchronicznie.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).
