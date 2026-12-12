# schema-fingerprint

[All tools](../../README.md#utilities)

Reads a CamCraft clone read-only, hashes the normalised shape of every saved project type that derives `Serialize` or `Deserialize`, and reports a shape change with no version bump or no migration fixture. The contract is `lane/schema-fingerprint.toml`; findings use the shared form of CamCraftLabs#34. The 20-merge replay is recorded in [docs/schema-fingerprint-replay.md](../schema-fingerprint-replay.md); method and limits are in [docs/schema-fingerprint.md](../schema-fingerprint.md).

```sh
cargo run --release -p schema-fingerprint -- replay --checkout <camcraft> --ref upstream/main --count 20 --format markdown
```
