# Gravity feed sizing messages

`mold make` uses the English catalog for the gravity feed system's choke
explanation and its input errors. The aluminium explanation includes the
casting weight, pour rate, thinnest section, sprue height, density and citation.
For a metal without a sourced pour rate, the note still says that the rate is
not known and explains the fallback sprue size.

From the repository root:

```sh
cargo run --locked -p mold -- make data/mold/parts/thick.brep.json --process gravity-permanent --material aluminium-a356 --part-body thick --out /tmp/gravity-feed-mold.json
```

The command writes a SolidCraft mold script and prints the sizing notes.
Use `--process zamak-gravity --material zamak-3` to see the unknown-rate note.

The four `feed_cast.*` ids cover the two explanations, invalid choke inputs
and missing material density. Weight, rate and thinnest section retain three
decimal places, sprue height two, and density and diagnostic values their
existing formatting. Missing or unknown languages fall back to English.

```sh
cargo test --locked -p mold --test cast_feed_catalog
cargo test --locked -p mold --test catalog
```

The catalog guard now rejects inline user text in `cast_feed.rs`. This completes
that module's migration for #711; the remaining casting modules, shared data
text, translated catalogs and SolidCraft locale selection remain on the issue.

Fold-in: these entries and calls belong with the existing Moldability catalog
in the shared `mold` crate. There are no new dependencies. This wording move
makes no critical decision requiring a decision file under `AGENTS.md`.
