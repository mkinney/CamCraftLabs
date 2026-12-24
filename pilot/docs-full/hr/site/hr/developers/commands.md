+++
title = "Naredbe i poništavanje"
description = "Svaka je izmjena dokumenta naredba koja se može poništiti."
weight = 2
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

## Sve je naredba

Izmjena dokumenta nikada nije izravan upis u polje iz korisničkog sučelja. Ona je **naredba**: vrijednost koja zna kako se primijeniti na ECS svijet i kako se točno obrnuti.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Povijest (`History` u `crates/app/src/commands/mod.rs`) linearni je undo/redo stog izvršenih naredbi i jedini je mjerodavni izvor o tome što poništavanje (Ctrl+Z, Cmd+Z na macOS-u) i ponavljanje (Ctrl+Y, Cmd+Y na macOS-u) mogu učiniti. Izvršavanje nove naredbe briše stog za ponavljanje. Povijest također prati dubinu pri zadnjem spremanju, tako da poništavanje sve do spremljenog stanja ponovno čini dokument neizmijenjenim.

Primjeri: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Prolazno stanje prikaza (prelazak pokazivačem, kamera, pretpregledi povlačenja mišem, položaj reprodukcije simulacije) radi u načinu immediate mode i ne može se poništiti.

## Provjera pri stvaranju

Naredba provjerava svoj ulaz kada se stvara, a ne kada se izvršava. Neispravan pripremak, prazan naziv stezanja ili promjena koja ništa ne mijenja odbijaju se uz `CommandError` koji imenuje problem, tako da neispravan ulaz nikad ne ulazi u povijest, a `apply` / `invert` obični su upisi koji ne mogu zakazati na pola puta.

## Naredbe dolaze s MCP alatom

`camcraft-cli mcp` pokreće poslužitelj za Model Context Protocol koji AI agentu omogućuje upravljanje programom CamCraft; njegovi alati (u `crates/app/src/mcp/`) pozivaju iste poništive naredbe koje koristi grafičko sučelje. Kako ga pokrenuti i koristiti opisano je u [vodiču za AI agente (MCP)](@/guide/automate/mcp.md). Pull request koji dodaje naredbu vidljivu korisniku dodaje i njezin MCP alat ili za njega otvara naknadni issue.

## Brisanje oslobađa sve

Brisanje entiteta oslobađa svaki resurs koji je uz njega vezan, na primjer spremljenu putanju alata i mreže preostalog materijala izbrisane operacije. Curenje resursa smatra se kritičnom greškom.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
