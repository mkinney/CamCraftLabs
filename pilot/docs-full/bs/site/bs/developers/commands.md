+++
title = "Komande i poništavanje"
description = "Svaka izmjena dokumenta je komanda koja se može poništiti."
weight = 2
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

## Sve je komanda

Izmjena dokumenta nikada nije direktan upis u polje iz korisničkog interfejsa. To je **komanda**: vrijednost koja zna kako se primijeniti na ECS svijet i kako se tačno poništiti.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Historija (`History` u `crates/app/src/commands/mod.rs`) je linearni stek izvršenih komandi za poništavanje i ponavljanje, i ona je jedini mjerodavni izvor za ono što mogu poništavanje (Ctrl+Z, Cmd+Z na macOS-u) i ponavljanje (Ctrl+Y, Cmd+Y na macOS-u). Izvršavanje nove komande briše stek za ponavljanje. Historija također prati dubinu pri posljednjem spremanju, tako da poništavanjem do spremljene tačke dokument ponovo postaje neizmijenjen.

Primjeri: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Privremeno stanje prikaza (prelazak pokazivačem, kamera, pregledi pri povlačenju, položaj reprodukcije simulacije) radi u neposrednom režimu (immediate-mode) i ne može se poništiti.

## Provjera pri kreiranju

Naredba provjerava svoj ulaz kada se kreira, a ne kada se izvršava. Neispravan pripremak, prazan naziv postavke ili izmjena koja ništa ne mijenja odbija se uz `CommandError` u kojem je problem imenovan, tako da neispravan unos nikada ne ulazi u historiju, a `apply` / `invert` su obični upisi koji ne mogu zakazati na pola puta.

## Naredbe dolaze s MCP alatom

`camcraft-cli mcp` pokreće Model Context Protocol server koji AI agentu omogućava da upravlja programom CamCraft; njegovi alati (u `crates/app/src/mcp/`) pozivaju iste poništive naredbe koje koristi i GUI. Kako ga pokrenuti i koristiti opisano je u [vodiču za AI agente (MCP)](@/guide/automate/mcp.md). Pull request koji dodaje naredbu vidljivu korisniku dodaje i njen MCP alat ili za njega otvara naknadni issue.

## Brisanje oslobađa sve

Brisanje entiteta oslobađa svaki resurs koji je uz njega vezan, na primjer keširanu putanju alata i mreže preostalog materijala izbrisane operacije. Curenje resursa smatra se kritičnom greškom.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
