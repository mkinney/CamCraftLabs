+++
title = "Commando's en ongedaan maken"
description = "Elke wijziging aan het document is een commando dat ongedaan kan worden gemaakt."
weight = 2
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

## Alles is een commando

Een wijziging aan het document is nooit een rechtstreekse schrijfactie naar een veld vanuit de UI. Het is een **commando**: een waarde die weet hoe ze zichzelf op de ECS-wereld toepast en hoe ze zichzelf exact omkeert.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

De geschiedenis (`History` in `crates/app/src/commands/mod.rs`) is een lineaire undo/redo-stack van uitgevoerde commando's, en ze is de enige bron van waarheid voor wat ongedaan maken (Ctrl+Z, Cmd+Z op macOS) en opnieuw uitvoeren (Ctrl+Y, Cmd+Y op macOS) kunnen doen. Het uitvoeren van een nieuw commando wist de redo-stack. De geschiedenis houdt ook de diepte bij de laatste keer opslaan bij, zodat het document weer als ongewijzigd geldt wanneer u ongedaan maakt tot aan het opgeslagen punt.

Voorbeelden: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Tijdelijke weergavetoestand (hover, camera, sleepvoorbeelden, de afspeelpositie van de simulatie) is immediate-mode en kan niet ongedaan worden gemaakt.

## Valideren bij het opbouwen

Een commando controleert zijn invoer wanneer het wordt opgebouwd, niet wanneer het wordt uitgevoerd. Ongeldig ruw materiaal, een lege opspanningsnaam of een wijziging die niets verandert, wordt geweigerd met een `CommandError` die het probleem benoemt, zodat foute invoer nooit in de geschiedenis terechtkomt, en `apply` / `invert` gewone schrijfacties zijn die niet halverwege kunnen mislukken.

## Commando's worden geleverd met een MCP-tool

`camcraft-cli mcp` start een Model Context Protocol-server waarmee een AI-agent CamCraft kan aansturen; de gereedschappen ervan (in `crates/app/src/mcp/`) roepen dezelfde commando's aan die ongedaan kunnen worden gemaakt en die de GUI gebruikt. Hoe u de server start en gebruikt, staat in de [handleiding over AI-agents (MCP)](@/guide/automate/mcp.md). Een pull request dat een commando voor de gebruiker toevoegt, voegt ook het bijbehorende MCP-gereedschap toe, of maakt daarvoor een vervolg-issue aan.

## Verwijderen geeft alles vrij

Bij het verwijderen van een entiteit worden alle eraan gekoppelde resources vrijgegeven, bijvoorbeeld de gecachte gereedschapsbaan en restmateriaalrasters van een verwijderde bewerking. Een lek wordt als een kritieke bug behandeld.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
