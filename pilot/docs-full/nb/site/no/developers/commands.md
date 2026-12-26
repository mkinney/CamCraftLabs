+++
title = "Kommandoer og angring"
description = "Hver endring i dokumentet er en kommando som kan angres."
weight = 2
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

## Alt er en kommando

En endring i dokumentet er aldri en direkte skriving til et felt fra brukergrensesnittet. Den er en **kommando**: en verdi som vet hvordan den skal utføre seg selv på ECS-verdenen, og hvordan den skal reversere seg selv nøyaktig.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Historikken (`History` i `crates/app/src/commands/mod.rs`) er en lineær angre/gjør om-stakk med utførte kommandoer, og den er den eneste sannhetskilden for hva angre (Ctrl+Z, Cmd+Z på macOS) og gjør om (Ctrl+Y, Cmd+Y på macOS) kan gjøre. Når en ny kommando utføres, tømmes gjør om-stakken. Historikken holder også rede på dybden ved siste lagring, slik at dokumentet blir uendret igjen når du angrer tilbake til det lagrede punktet.

Eksempler: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Flyktig visningstilstand (peker over objekt, kamera, forhåndsvisning ved dra, avspillingsposisjonen i simuleringen) håndteres i immediate-mode og kan ikke angres.

## Validering ved oppretting

En kommando kontrollerer inndataene når den bygges, ikke når den kjøres. Et feilformet emne, et tomt oppspenningsnavn eller en endring som ikke endrer noe, avvises med en `CommandError` som navngir problemet, slik at ugyldige inndata aldri kommer inn i historikken, og `apply` / `invert` er rene skrivinger som ikke kan feile halvveis.

## Kommandoer leveres med et MCP-verktøy

`camcraft-cli mcp` kjører en Model Context Protocol-server som lar en AI-agent styre CamCraft; verktøyene i den (i `crates/app/src/mcp/`) kaller de samme angrbare kommandoene som det grafiske brukergrensesnittet bruker. Hvordan du kjører og bruker den, står i [veiledningen for AI-agenter (MCP)](@/guide/automate/mcp.md). En pull request som legger til en brukerrettet kommando, legger også til MCP-verktøyet for den, eller oppretter en oppfølgingssak for det.

## Sletting frigjør alt

Når en entitet slettes, frigjøres alle ressurser som er knyttet til den, for eksempel den bufrede verktøybanen og gitternettene for restmateriale til en slettet operasjon. En lekkasje behandles som en kritisk feil.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
