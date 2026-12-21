# Gravity mold creation text

Gravity mold creation errors and cut labels now use stable English
`make_cast.*` catalog IDs. Missing or unknown languages use English.
The cut labels and generated geometry keep their existing values.

Try the existing command:

```sh
cargo run --locked -p mold -- make data/mold/parts/thick.brep.json --process gravity-permanent --material aluminium-a356 --part-body thick --out /tmp/gravity-mold.json
```

The same catalog covers Zamak gravity molds. The source guard now refuses inline
user-visible text in `cast_make.rs`. Tests check both processes' cut labels
and fallback for every migrated entry. No translated catalog is added.

For CamCraft fold-in, carry the catalog entries, creation call sites and tests
together. Locale selection still awaits the host API. Other casting modules
and reviewed translations remain under CamCraftLabs#711.
