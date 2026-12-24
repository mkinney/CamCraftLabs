+++
title = "Komandas un atsaukšana"
description = "Katra dokumenta izmaiņa ir atsaucama komanda."
weight = 2
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

## Viss ir komanda

Dokumenta izmaiņa nekad nav tieša lauka ierakstīšana no UI. Tā ir **komanda**: vērtība, kas zina, kā sevi pielietot ECS pasaulei un kā sevi precīzi apvērst.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Vēsture (`History` failā `crates/app/src/commands/mod.rs`) ir izpildīto komandu lineārs atsaukšanas/atatsaukšanas steks, un tā ir vienīgais patiesības avots par to, ko var darīt atsaukšana (Ctrl+Z, macOS – Cmd+Z) un atatsaukšana (Ctrl+Y, macOS – Cmd+Y). Jaunas komandas izpilde notīra atatsaukšanas steku. Vēsture arī seko steka dziļumam pēdējās saglabāšanas brīdī, tāpēc, atsaucot līdz saglabātajam stāvoklim, dokuments atkal ir bez izmaiņām.

Piemēri: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Īslaicīgais skata stāvoklis (kursora novietojums virs objekta, kamera, vilkšanas priekšskatījumi, simulācijas atskaņošanas pozīcija) darbojas tūlītējā režīmā (immediate mode) un nav atsaucams.

## Validācija izveides brīdī

Komanda pārbauda savus ievaddatus tad, kad to izveido, nevis tad, kad to izpilda. Nepareizi veidota sagatave, tukšs uzstādījuma nosaukums vai izmaiņa, kas neko nemaina, tiek noraidīta ar `CommandError`, kurā nosaukta problēma, tāpēc nederīgi ievaddati nekad nenonāk vēsturē, un `apply` / `invert` ir vienkāršas ierakstīšanas darbības, kas nevar neizdoties pusceļā.

## Komandas tiek piegādātas kopā ar MCP instrumentu

`camcraft-cli mcp` palaiž Model Context Protocol serveri, kas ļauj MI aģentam vadīt CamCraft; tā instrumenti (mapē `crates/app/src/mcp/`) izsauc tās pašas atsaucamās komandas, ko izmanto grafiskā saskarne. Kā to palaist un lietot, aprakstīts [MI aģentu (MCP) rokasgrāmatā](@/guide/automate/mcp.md). Izmaiņu pieprasījums (pull request), kas pievieno lietotājam pieejamu komandu, pievieno arī tās MCP instrumentu vai piesaka tam turpinājuma pieteikumu (issue).

## Dzēšana atbrīvo visu

Dzēšot entītiju, tiek atbrīvoti visi tai piesaistītie resursi, piemēram, dzēstas operācijas kešotā instrumenta trajektorija un atlikušā materiāla režģi. Resursu noplūdi uzskata par kritisku kļūdu.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
