---
issue: 711
summary: "The first plugin translation (German, Machinability plugin) is an agent translation that uses SolidCraft's words for SolidCraft things and glossary words for shop things"
---

<!-- provenance: decision record for the German catalog of the Machinability plugin (CamCraftLabs#711); our own text. -->
## CamCraftLabs#711 - German texts for the Machinability plugin

**Decided.** `crates/machinability-plugin/src/text/de.rs` holds a German text for every English id. It
is an agent translation (claude-opus-5-5, 2026-12-22) that no native speaker has checked, and its
header says so, as the owner asked on CamCraftLabs#711 (2026-12-19). The words come from two places:
- things in SolidCraft (design, feature, body, face, Fillet feature) take the word of SolidCraft's
  German catalog as the glossary records it in `data/glossary/de-solidcraft.tsv` (Konstruktion,
  Merkmal, Körper, Fläche), as the Make Parametric plugin's `de.json` does;
- shop words take the book word of `data/glossary/de-books*.tsv` (Aufspannung, Rohteil, Fase,
  Schaftfräser, Verfahrweg), else the agent word of `de-products-agent.tsv` (Befund, Kernloch).

What a user or a script types (words in backticks or straight quotes: `set-intent`, `remove "all"`,
`no costly`, yes, no) and SolidCraft's English menu names that the glossary does not have (Visual Style,
Wireframe, Preferences > Plugins) stay in English. `tests/text_de.rs` checks this, the limits of each
place that shows a text, and that a name in „German quotes“ is the German name of the button or
command.

**Why.** The plugin still shows English, because SolidCraft does not tell plugins the language yet
(`text::language()`). A catalog in the repository lets the translation be read and corrected before it
shows, and proves that a second language fits the panel's 44-character rows and SolidCraft's limits.

**Dropped.**
- *Book words for SolidCraft things* (Feature, Verrundung): the user reads them next to SolidCraft's
  own German menus.
- *Waiting for a native reviewer*: not our rule for our own plugins (owner, CamCraftLabs#711).

**Open.** The `machinability` crate's own catalog (finding texts, verdicts) and the Moldability plugin
have no German yet; the other glossary languages follow the same way.
