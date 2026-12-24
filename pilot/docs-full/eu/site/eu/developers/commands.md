+++
title = "Komandoak eta desegitea"
description = "Dokumentuaren aldaketa oro desegin daitekeen komando bat da."
weight = 2
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

## Dena da komando bat

Dokumentuaren aldaketa bat ez da inoiz interfazetik eremu batean zuzenean idaztea. **Komando** bat da: bere burua ECS munduan aplikatzen eta bere burua zehatz-mehatz alderantzikatzen dakien balio bat.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Historia (`History`, `crates/app/src/commands/mod.rs` fitxategian) exekutatutako komandoen desegite/berregite pila lineal bat da, eta egiaren iturri bakarra da desegiteak (Ctrl+Z, Cmd+Z macOS-en) eta berregiteak (Ctrl+Y, Cmd+Y macOS-en) zer egin dezaketen erabakitzeko. Komando berri bat exekutatzeak berregite-pila husten du. Historiak azken gordetzean zegoen sakonera ere gordetzen du; beraz, gordetako punturaino deseginez gero, dokumentua berriro aldaketarik gabekotzat hartzen da.

Adibideak: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Bistaren behin-behineko egoera (kurtsorea gainean jartzea, kamera, arrastatze-aurrebistak, simulazioaren erreprodukzio-posizioa) berehalako moduan (immediate-mode) kudeatzen da eta ezin da desegin.

## Balidatu eraikitzean

Komando batek bere sarrera eraikitzen denean egiaztatzen du, ez exekutatzen denean. Gaizki osatutako lehengai bat, konfigurazio-izen huts bat edo ezer aldatzen ez duen aldaketa bat arazoa izendatzen duen `CommandError` batekin baztertzen da; beraz, sarrera txarra ez da inoiz historian sartzen, eta `apply` / `invert` idazketa soilak dira, erdibidean huts egin ezin dutenak.

## Komandoak MCP tresna batekin datoz

`camcraft-cli mcp` komandoak Model Context Protocol zerbitzari bat exekutatzen du, AI agente bati CamCraft gidatzen uzten diona; haren tresnek (`crates/app/src/mcp/` karpetan) GUIak erabiltzen dituen komando desegingarri berberak deitzen dituzte. Nola exekutatu eta erabili [AI agenteak (MCP) gidan](@/guide/automate/mcp.md) azaltzen da. Erabiltzailearentzako komando bat gehitzen duen pull request batek haren MCP tresna ere gehitzen du, edo horretarako jarraipen-gai bat irekitzen du.

## Ezabatzeak dena askatzen du

Entitate bat ezabatzeak hari lotutako baliabide guztiak askatzen ditu, adibidez ezabatutako eragiketa baten cachean gordetako erremintaren ibilbidea eta aurreko erremintak utzitako materialaren sareak. Baliabide-ihes bat errore kritikotzat jotzen da.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
