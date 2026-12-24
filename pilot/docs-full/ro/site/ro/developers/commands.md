+++
title = "Comenzi și anulare"
description = "Fiecare modificare a documentului este o comandă care poate fi anulată."
weight = 2
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

## Totul este o comandă

O modificare a documentului nu este niciodată o scriere directă a unui câmp, făcută din UI. Este o **comandă**: o valoare care știe să se aplice asupra lumii ECS și să se inverseze exact.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Istoricul (`History` în `crates/app/src/commands/mod.rs`) este o stivă liniară de anulare/refacere a comenzilor executate și este singura sursă de adevăr pentru ceea ce pot face anularea (Ctrl+Z, Cmd+Z pe macOS) și refacerea (Ctrl+Y, Cmd+Y pe macOS). Executarea unei comenzi noi golește stiva de refacere. Istoricul reține și adâncimea la ultima salvare, astfel încât anularea până la punctul salvat face documentul din nou nemodificat.

Exemple: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Starea temporară a vederii (trecerea cursorului, camera, previzualizările la tragere, poziția de redare a simulării) este în mod imediat (immediate-mode) și nu poate fi anulată.

## Validare la creare

O comandă își verifică datele de intrare când este creată, nu când este executată. Un semifabricat definit greșit, un nume de amplasare gol sau o modificare fără efect este refuzată cu un `CommandError` care indică problema, astfel încât datele greșite nu ajung niciodată în istoric, iar `apply` / `invert` sunt scrieri simple care nu pot eșua la jumătate.

## Comenzile sunt livrate cu un instrument MCP

`camcraft-cli mcp` pornește un server Model Context Protocol care permite unui agent AI să comande CamCraft; instrumentele sale (în `crates/app/src/mcp/`) apelează aceleași comenzi anulabile pe care le folosește interfața grafică. Modul de pornire și de utilizare este descris în [ghidul pentru agenți AI (MCP)](@/guide/automate/mcp.md). Un pull request care adaugă o comandă destinată utilizatorului adaugă și instrumentul său MCP sau creează un issue ulterior pentru acesta.

## Ștergerea eliberează totul

Ștergerea unei entități eliberează toate resursele atașate acesteia, de exemplu traseul de sculă memorat în cache și caroiajele materialului rămas ale unei operații șterse. O scurgere de resurse este tratată ca o eroare critică.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
