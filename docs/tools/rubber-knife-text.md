# Rubber knife-edge messages

The Moldability panel and `mold check` use the same English catalog for
RUBBER-KNIFE-EDGE findings: a sharp wedge, a narrow flat and a rounded tip.
Numeric formatting, rule thresholds and severity keep their existing behavior.
Unknown languages fall back to English; no translated catalog is added.

From the repository root:

```sh
cargo run --locked -p mold -- check data/mold/test-parts/rubber_seal_knife.brep.json --process rubber --material rubber --pull +y
```

This reports the sharp lip and its measured flat against the rule limit.
The catalog regression test checks all three tip messages and their measurements:

```sh
cargo test --locked -p mold rubber_knife
cargo test --locked -p mold --test catalog
```

The catalog test also rejects inline user text in `rubber_knife.rs`.
This completes that module's message migration for CamCraftLabs#711.
Other rubber geometry and casting messages, translations and host locale
selection remain part of that issue.
