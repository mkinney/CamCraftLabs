# flow-telemetry

[All tools](../../README.md#utilities)

The flow of a repository's pull requests for a date range, from public GitHub data: PRs opened and merged, hours in each state (draft, ready, merge-ready), the merge-ready queue weighted by time, reviews per merged PR by reviewer role, and red-main minutes; `compare` puts two ranges side by side. It only reads, and it never asks GitHub for a login, so no person is named. New (CamCraftLabs#118, velocity council idea 10). See [docs/flow-telemetry.md](../flow-telemetry.md) and the [sample week](../velocity/flow-telemetry/2026-11-30-week.md).

```sh
target/release/flow-telemetry report --repo NeoTech/Camcraft --from 2026-11-30 --to 2026-12-07 --workflow post-merge.yml
```
