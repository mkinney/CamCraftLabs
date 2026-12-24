+++
title = "Ordres i desfer"
description = "Cada canvi al document és una ordre que es pot desfer."
weight = 2
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

## Tot és una ordre

Un canvi al document no és mai una escriptura directa d'un camp des de la interfície d'usuari. És una **ordre**: un valor que sap com aplicar-se al món ECS i com invertir-se exactament.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

L'historial (`History` a `crates/app/src/commands/mod.rs`) és una pila lineal de desfer/refer amb les ordres executades, i és l'única font de veritat sobre què poden fer desfer (Ctrl+Z, Cmd+Z a macOS) i refer (Ctrl+Y, Cmd+Y a macOS). Executar una ordre nova buida la pila de refer. L'historial també registra la profunditat en el moment de l'últim desament, de manera que, en desfer fins al punt desat, el document torna a quedar sense canvis pendents.

Exemples: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. L'estat efímer de la vista (passar el cursor per damunt, càmera, previsualitzacions d'arrossegament, la posició de reproducció de la simulació) és en mode immediat i no es pot desfer.

## Validació en el moment de la construcció

Una ordre comprova la seva entrada quan es construeix, no quan s'executa. Un material en brut mal format, un nom d'estacada buit o un canvi que no canvia res es rebutgen amb un `CommandError` que indica el problema, de manera que les entrades incorrectes no arriben mai a l'historial, i `apply` / `invert` són escriptures simples que no poden fallar a mig camí.

## Les ordres s'entreguen amb una eina MCP

`camcraft-cli mcp` executa un servidor Model Context Protocol que permet que un agent d'IA faci funcionar CamCraft; les seves eines (a `crates/app/src/mcp/`) criden les mateixes ordres que es poden desfer que fa servir la interfície gràfica. Com executar-lo i fer-lo servir s'explica a la [guia d'agents d'IA (MCP)](@/guide/automate/mcp.md). Una pull request que afegeix una ordre per a l'usuari també n'afegeix l'eina MCP, o bé obre una incidència de seguiment per a aquesta.

## En suprimir, tot s'allibera

En suprimir una entitat s'alliberen tots els recursos que té associats, per exemple les malles en memòria cau de la trajectòria de l'eina i del material restant d'una operació suprimida. Una fuita de recursos es tracta com un error crític.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
