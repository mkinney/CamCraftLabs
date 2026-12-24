+++
title = "Parancsok és visszavonás"
description = "A dokumentum minden módosítása visszavonható parancs."
weight = 2
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

## Minden egy parancs

A dokumentum módosítása soha nem a felhasználói felületről végzett közvetlen mezőírás. Hanem egy **parancs**: egy érték, amely tudja, hogyan alkalmazza magát az ECS-világra, és hogyan fordítsa vissza magát pontosan.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Az előzmények (`History` itt: `crates/app/src/commands/mod.rs`) a végrehajtott parancsok lineáris visszavonási/újbóli végrehajtási verme, és ez az egyetlen mérvadó forrása annak, hogy mit tehet a visszavonás (Ctrl+Z, macOS-en Cmd+Z) és az újbóli végrehajtás (Ctrl+Y, macOS-en Cmd+Y). Egy új parancs végrehajtása kiüríti az újbóli végrehajtás vermét. Az előzmények az utolsó mentéskori mélységet is nyilvántartják, így ha a mentett pontig visszavon, a dokumentum ismét módosítatlannak számít.

Példák: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. A múlékony nézetállapot (rámutatás, kamera, húzási előnézetek, a szimuláció lejátszási pozíciója) azonnali módú (immediate-mode), és nem vonható vissza.

## Ellenőrzés létrehozáskor

A parancs a bemenetét a létrehozásakor ellenőrzi, nem a futtatásakor. A hibás előgyártmányt, az üres felfogásnevet vagy a semmit sem módosító változtatást a program a problémát megnevező `CommandError` hibával utasítja el, így hibás bemenet soha nem kerül az előzményekbe, az `apply` / `invert` pedig egyszerű írás, amely nem hiúsulhat meg félúton.

## A parancsokhoz MCP-eszköz is jár

A `camcraft-cli mcp` egy Model Context Protocol kiszolgálót futtat, amellyel egy MI-ügynök vezérelheti a CamCraft programot; az eszközei (itt: `crates/app/src/mcp/`) ugyanazokat a visszavonható parancsokat hívják, amelyeket a grafikus felület is használ. A futtatása és használata az [MI-ügynökök (MCP) útmutatóban](@/guide/automate/mcp.md) található. A felhasználó számára elérhető parancsot hozzáadó pull request a hozzá tartozó MCP-eszközt is hozzáadja, vagy egy követő issue-t nyit rá.

## A törlés mindent felszabadít

Egy entitás törlése minden hozzá kapcsolt erőforrást felszabadít, például egy törölt művelet gyorsítótárazott szerszámpályáját és maradékanyag-rácshálóit. A memóriaszivárgás kritikus hibának számít.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
