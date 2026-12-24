+++
title = "Příkazy a vrácení zpět"
description = "Každá změna dokumentu je příkaz, který lze vrátit zpět."
weight = 2
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

## Všechno je příkaz

Změna dokumentu nikdy není přímý zápis do datového pole z UI. Je to **příkaz**: hodnota, která se umí sama provést ve světě ECS a umí se sama přesně invertovat.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Historie (`History` v `crates/app/src/commands/mod.rs`) je lineární zásobník undo/redo provedených příkazů a je jediným zdrojem pravdy o tom, co mohou provést funkce Zpět (Ctrl+Z, v macOS Cmd+Z) a Znovu (Ctrl+Y, v macOS Cmd+Y). Provedení nového příkazu vymaže zásobník redo. Historie také sleduje hloubku při posledním uložení, takže po vrácení zpět do uloženého stavu je dokument opět beze změn.

Příklady: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Dočasný stav zobrazení (najetí myší, kamera, náhledy při tažení, pozice přehrávání simulace) funguje v režimu immediate mode a nelze ho vrátit zpět.

## Ověření při vytvoření

Příkaz kontroluje svůj vstup při svém vytvoření, ne při spuštění. Chybně zadaný polotovar, prázdný název upnutí nebo změna, která nic nemění, se odmítne s `CommandError`, která problém pojmenuje, takže se chybný vstup nikdy nedostane do historie a `apply` / `invert` jsou prosté zápisy, které nemohou selhat v polovině.

## Příkazy se dodávají s nástrojem MCP

`camcraft-cli mcp` spouští server Model Context Protocol, který umožňuje agentovi AI ovládat CamCraft; jeho nástroje (v `crates/app/src/mcp/`) volají tytéž vratné příkazy, které používá grafické rozhraní. Jak jej spustit a používat, popisuje [průvodce agenty AI (MCP)](@/guide/automate/mcp.md). Pull request, který přidává příkaz pro uživatele, přidává také jeho nástroj MCP, nebo pro něj založí navazující issue.

## Smazání uvolní všechno

Smazání entity uvolní všechny prostředky, které jsou k ní připojené, například dráhy nástroje uložené v mezipaměti a sítě zbytkového materiálu smazané operace. Únik prostředků se považuje za kritickou chybu.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
