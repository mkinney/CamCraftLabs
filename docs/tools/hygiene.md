# hygiene

[All tools](../../README.md#utilities)

Five mechanical checks over a CamCraft ref, one script each: links (`lychee`), spelling (`typos`), licences and bans (`cargo-deny`), advisories (`cargo-audit`) and semver (`cargo-semver-checks`). Nothing is filed on CamCraft. Merged, with a [baseline run](../hygiene-baseline.md) (CamCraftLabs#56). See [hygiene/README.md](../../hygiene/README.md).

```sh
hygiene/run-all.sh <camcraft-clone> <ref> <out>
```
