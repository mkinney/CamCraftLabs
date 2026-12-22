# Casting check messages

Gravity casting process and material errors, draft-script guidance and feeder
findings use stable `cast_check.*` English catalog IDs. Missing or unknown
languages use English. Wording, numeric precision, geometry and rule limits
are unchanged.

Run the existing checker:

```sh
cargo run --locked -p mold -- check data/mold/parts/thick.brep.json --process gravity-permanent --material aluminium-a356
```

The same messages reach the CLI and plugin reports. This change prepares
`cast.rs` for reviewed translations; it adds no translated text or host locale
selection. The inline-text guard rejects new messages written directly in that
module. Other casting modules and shared rule data remain part of #711.

For CamCraft fold-in, carry the module, its catalog entries and regressions
together with the existing catalog support.
