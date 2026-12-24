+++
title = "Kommandoer og fortryd"
description = "Hver ændring af dokumentet er en kommando, der kan fortrydes."
weight = 2
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

## Alt er en kommando

En ændring af dokumentet sker aldrig ved, at brugerfladen skriver direkte til et felt. Den er en **kommando**: en værdi, der ved, hvordan den anvender sig selv på ECS-verdenen, og hvordan den inverterer sig selv nøjagtigt.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Historikken (`History` i `crates/app/src/commands/mod.rs`) er en lineær fortryd/gentag-stak af udførte kommandoer, og den er den eneste autoritative kilde til, hvad fortryd (Ctrl+Z, Cmd+Z på macOS) og gentag (Ctrl+Y, Cmd+Y på macOS) kan gøre. Når en ny kommando udføres, ryddes gentag-stakken. Historikken holder også styr på dybden ved den seneste lagring, så dokumentet igen er uændret, når man fortryder tilbage til det gemte punkt.

Eksempler: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Flygtig visningstilstand (hover, kamera, forhåndsvisning ved træk, simuleringens afspilningsposition) er immediate-mode og kan ikke fortrydes.

## Validér ved oprettelsen

En kommando kontrollerer sit input, når den oprettes, ikke når den køres. Et fejlbehæftet råmateriale, et tomt opspændingsnavn eller en ændring uden virkning afvises med en `CommandError`, der navngiver problemet, så ugyldigt input aldrig kommer ind i historikken, og `apply` / `invert` er simple skrivninger, der ikke kan fejle halvvejs.

## Kommandoer leveres med et MCP-værktøj

`camcraft-cli mcp` kører en Model Context Protocol-server, der lader en AI-agent styre CamCraft; dens værktøjer (i `crates/app/src/mcp/`) kalder de samme kommandoer, der kan fortrydes, som GUI'en bruger. Hvordan man kører og bruger den, står i [vejledningen til AI-agenter (MCP)](@/guide/automate/mcp.md). En pull request, der tilføjer en kommando til brugeren, tilføjer også kommandoens MCP-værktøj eller opretter et opfølgende issue for det.

## Sletning frigiver alt

Når en entitet slettes, frigives alle ressourcer, der er knyttet til den, for eksempel de cachelagrede gitre for værktøjsbanen og restmaterialet i en slettet operation. En lækage behandles som en kritisk fejl.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
