+++
title = "Rigenerare tutto da un agente"
description = "Ricreare ogni percorso dell'utensile del programma tramite MCP, come unico passo di annullamento."
weight = 4
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Un agente collegato al [server MCP](@/guide/automate/mcp.md) può ricreare l'intero programma, come **Regenerate all** nell'app:

```
generate { "all": true }
```

- Ogni lavorazione del programma viene rigenerata nell'ordine del programma, che sia aggiornata o no.
- L'intera chiamata è un unico passo di annullamento: un solo `undo` ripristina tutti i risultati precedenti.
- Una lavorazione rifiutata non interrompe la chiamata. L'errore indica ogni lavorazione rifiutata, una per riga, poi `generated: A, B` con le lavorazioni che sono state generate.
- `all` non può essere indicato insieme a `name`. `all: false` equivale a un semplice `generate`, che salta le lavorazioni già aggiornate.

In modalità **Headless** (`camcraft-cli mcp`) la chiamata viene eseguita dal processo in background, una lavorazione alla volta, e non scrive nulla finché l'ultima non è terminata:

- Una `notifications/cancelled` per la chiamata lascia il documento com'era.
- Una modifica o un annullamento durante l'esecuzione scarta l'intera chiamata (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Un secondo `generate` viene rifiutato mentre la chiamata è in esecuzione.

Nella modalità collegata (`--connect`) la chiamata viene eseguita in modo sincrono.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
