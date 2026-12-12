# never-crash

[All tools](../../README.md#utilities)

Property tests (`proptest`) and fuzz targets (`cargo-fuzz`) that feed degenerate input to CamCraft's public crates (mesh and STEP readers, regions, pocket and contour, post). The rule: a clean error or a valid result, never a panic or a hang. It is its own workspace in [`harness/never-crash`](../../harness/never-crash), and the nightly workflow runs it. Merged (CamCraftLabs#25). Targets and properties: [docs/never-crash.md](../never-crash.md).

```sh
sh harness/never-crash/run.sh clone   # read-only clone of CamCraft main
sh harness/never-crash/run.sh short   # corpus replay and the short property run
```
