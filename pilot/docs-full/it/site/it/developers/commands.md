+++
title = "Comandi e annullamento"
description = "Ogni modifica al documento è un comando annullabile."
weight = 2
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

## Tutto è un comando

Una modifica al documento non è mai una scrittura diretta di un campo da parte della UI. È un **comando**: un valore che sa come applicarsi al mondo ECS e come invertirsi in modo esatto.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

La cronologia (`History` in `crates/app/src/commands/mod.rs`) è uno stack lineare di annullamento/ripristino dei comandi eseguiti, ed è l'unica fonte di verità su ciò che possono fare l'annullamento (Ctrl+Z, Cmd+Z su macOS) e il ripristino (Ctrl+Y, Cmd+Y su macOS). L'esecuzione di un nuovo comando svuota lo stack di ripristino. La cronologia tiene traccia anche della profondità al momento dell'ultimo salvataggio, così che, annullando fino al punto salvato, il documento risulta di nuovo senza modifiche.

Esempi: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Lo stato effimero della vista (passaggio del mouse, camera, anteprime di trascinamento, posizione di riproduzione della simulazione) è in modalità immediata e non è annullabile.

## Validazione alla costruzione

Un comando controlla i propri dati di ingresso quando viene costruito, non quando viene eseguito. Un grezzo non valido, un nome di piazzamento vuoto o una modifica senza alcun effetto vengono rifiutati con un `CommandError` che indica il problema, così i dati errati non entrano mai nella cronologia, e `apply` / `invert` sono semplici scritture che non possono fallire a metà.

## I comandi sono forniti con uno strumento MCP

`camcraft-cli mcp` avvia un server Model Context Protocol che consente a un agente di IA di pilotare CamCraft; i suoi strumenti (in `crates/app/src/mcp/`) richiamano gli stessi comandi annullabili usati dalla GUI. Come avviarlo e usarlo è spiegato nella [guida agli agenti di IA (MCP)](@/guide/automate/mcp.md). Una pull request che aggiunge un comando rivolto all'utente aggiunge anche il relativo strumento MCP, oppure apre una issue successiva per realizzarlo.

## L'eliminazione libera tutto

L'eliminazione di un'entità libera tutte le risorse a essa collegate, per esempio il percorso dell'utensile e le mesh del materiale residuo memorizzati nella cache di una lavorazione eliminata. Una perdita di memoria è trattata come un bug critico.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
