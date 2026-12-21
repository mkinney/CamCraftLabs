# Check Haas bolt-line words

Use the checker from this checkout on your local program:

```sh
cargo run --locked -p camcraft-postcheck --example postcheck -- --control haas-ngc-mill program.nc
```

`G72 I10` warns about missing L. `G72 I10 L6` supplies both words.
`G72` warns about both I (hole spacing) and L (hole count). Findings cite
the stored page-checked 96-8210 Rev V facts at PDF p. 402. Library and browser
reports use the same compiled rules.

Only same-block word presence is checked. Values, hole geometry, drilling
cycles and machine safety are not validated. Expressions remain unevaluated;
G72 motion remains explicitly unfollowed. Other controls get no G72 word check.

## Add another cited rule

Create `crates/camcraft-postcheck/bindings/rules/<name>.json` with `control`
and a nonempty `rules` array. Use the existing Rule JSON format and cite facts
in `data/ncfacts`. The G72 file is an example. Add regression tests in their
own file and a critical decision for the change to accepted output.

Cargo collects fragments automatically in filename order after the existing
base rules. No shared registry edit is needed. A bad fragment returns an
error naming its file; unknown controls and behaviour settings are refused.
Required-word rules (`needed: true`) need a nonempty `codes` list. Code syntax
is validated in both trigger lists and compensation-plane `planes` lists.
Word-value limits may omit codes to apply to every block.
The citation test verifies the assembled rules. Custom JSON bindings loaded
with `Binding::from_json` do not inherit fragments.

```sh
cargo test --locked -p camcraft-postcheck -p postcheck-web
```
