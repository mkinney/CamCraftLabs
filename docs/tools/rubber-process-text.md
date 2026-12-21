# Rubber process messages

The Moldability plugin and `mold check` use the English catalog for rubber
hardness and undercut findings, input errors and the refusal to make a rubber
mold (CamCraftLabs#711).

Run a check on the repository's public example:

```sh
cargo run --locked -p mold -- check data/mold/parts/undercut.brep.json --process rubber --hardness 20
```

The report includes a hardness note and costly undercut findings with the
measured percentage and no cited limit. This catalog change preserves their
wording and the existing checks. It adds no translated language.

The strings have stable `rubber.*` ids in
`crates/mold/src/catalog/en/n_to_r.rs`. Named placeholders such as `{faces}`,
`{measured}` and `{h}` must survive a reviewed translation. Unknown or missing
languages use English. `mold::rubber::make_refused()` supplies the refusal text
at call time; it replaces the previous `MAKE_REFUSED` constant.

The knife-edge, hole, corner and parting-edge messages still have inline text
in `rubber_knife.rs` and `rubber_part.rs`. Native review and SolidCraft locale
selection remain pending under #711.
