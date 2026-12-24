+++
title = "Kommandon och ångra"
description = "Varje ändring av dokumentet är ett kommando som kan ångras."
weight = 2
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

## Allt är ett kommando

En ändring av dokumentet görs aldrig genom att användargränssnittet skriver direkt i ett fält. Den är ett **kommando**: ett värde som vet hur det ska tillämpa sig självt på ECS-världen och hur det ska invertera sig självt exakt.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Historiken (`History` i `crates/app/src/commands/mod.rs`) är en linjär ångra/gör om-stack med utförda kommandon, och den är den enda källan till vad ångra (Ctrl+Z, Cmd+Z på macOS) och gör om (Ctrl+Y, Cmd+Y på macOS) kan göra. När ett nytt kommando utförs töms gör om-stacken. Historiken håller också reda på djupet vid den senaste sparningen, så att dokumentet räknas som oändrat igen när man ångrar tillbaka till den sparade punkten.

Exempel: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Tillfälligt vytillstånd (hovring, kamera, förhandsvisningar vid dragning, simuleringens uppspelningsposition) hanteras i immediate mode och kan inte ångras.

## Validera när kommandot skapas

Ett kommando kontrollerar sina indata när det skapas, inte när det körs. Ett felaktigt utformat detaljämne, ett tomt namn på en uppställning eller en ändring som inte ändrar något avvisas med ett `CommandError` som anger vad problemet är, så att felaktiga indata aldrig kommer in i historiken, och `apply` / `invert` är enkla skrivningar som inte kan misslyckas halvvägs.

## Kommandon levereras med ett MCP-verktyg

`camcraft-cli mcp` kör en Model Context Protocol-server som låter en AI-agent styra CamCraft; serverns verktyg (i `crates/app/src/mcp/`) anropar samma ångringsbara kommandon som det grafiska gränssnittet använder. Hur du kör och använder den beskrivs i [guiden AI-agenter (MCP)](@/guide/automate/mcp.md). En pull request som lägger till ett kommando för användaren lägger också till dess MCP-verktyg, eller skapar ett uppföljningsärende för det.

## Borttagning frigör allt

När en entitet tas bort frigörs alla resurser som är knutna till den, till exempel de cachade gallernäten för verktygsbana och restmaterial hos en borttagen operation. En läcka behandlas som en kritisk bugg.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
