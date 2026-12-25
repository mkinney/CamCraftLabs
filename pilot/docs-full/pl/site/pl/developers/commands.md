+++
title = "Polecenia i cofanie"
description = "Każda zmiana w dokumencie jest poleceniem, które można cofnąć."
weight = 2
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

## Wszystko jest poleceniem

Zmiana w dokumencie nigdy nie jest bezpośrednim zapisem pola z poziomu interfejsu. Jest to **polecenie**: wartość, która wie, jak zastosować samą siebie do świata ECS i jak dokładnie odwrócić samą siebie.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Historia (`History` w `crates/app/src/commands/mod.rs`) to liniowy stos cofania i ponawiania wykonanych poleceń i jest jedynym źródłem prawdy o tym, co mogą zrobić cofanie (Ctrl+Z, Cmd+Z w macOS) i ponawianie (Ctrl+Y, Cmd+Y w macOS). Wykonanie nowego polecenia czyści stos ponawiania. Historia śledzi też głębokość stosu przy ostatnim zapisie, dzięki czemu cofnięcie do zapisanego stanu sprawia, że dokument znów nie ma niezapisanych zmian.

Przykłady: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Ulotny stan widoku (wskazywanie kursorem, kamera, podglądy przeciągania, pozycja odtwarzania symulacji) działa w trybie natychmiastowym (immediate mode) i nie można go cofnąć.

## Sprawdzanie przy tworzeniu

Polecenie sprawdza swoje dane wejściowe w chwili utworzenia, a nie w chwili wykonania. Błędnie zdefiniowany półfabrykat, pusta nazwa zamocowania lub zmiana, która niczego nie zmienia, są odrzucane z błędem `CommandError`, który wskazuje problem, dzięki czemu błędne dane nigdy nie trafiają do historii, a `apply` / `invert` to zwykłe zapisy, które nie mogą zawieść w połowie.

## Polecenia są dostarczane wraz z narzędziem MCP

`camcraft-cli mcp` uruchamia serwer Model Context Protocol, który pozwala agentowi AI sterować programem CamCraft; jego narzędzia (w `crates/app/src/mcp/`) wywołują te same odwracalne polecenia, których używa interfejs graficzny. Sposób uruchamiania i używania serwera opisuje [przewodnik po agentach AI (MCP)](@/guide/automate/mcp.md). Pull request, który dodaje polecenie dostępne dla użytkownika, dodaje też jego narzędzie MCP albo zakłada dla niego osobne zgłoszenie (issue) do późniejszej realizacji.

## Usunięcie zwalnia wszystko

Usunięcie encji zwalnia wszystkie przypisane do niej zasoby, na przykład zapisane w pamięci podręcznej tor narzędzia i siatki materiału resztkowego usuniętej operacji. Wyciek jest traktowany jako błąd krytyczny.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).
