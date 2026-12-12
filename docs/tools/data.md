# Data folders and council reports

[All tools](../../README.md#utilities)

| Folder | Holds |
|---|---|
| `data/ncfacts/` | Control facts, one `.jsonl` file for each control ([ncfacts](ncfacts.md)) |
| `data/refs/`, `data/formulas/` | References and formulas ([refs and formulas](refs-formulas.md)) |
| `data/machinability/` | Test parts (STEP and boundary form), expected scores and the rule list ([machinability](machinability.md)) |
| `data/mold/` | Mold check rules and materials, test parts (STEP and boundary form) and their expected findings ([mold](mold.md)) |
| `data/support/` | Posts, machines, capabilities, materials, tiers, status and software checks ([support-tiers](support-tiers.md)) |
| `schema/ncfacts-v1.schema.json` | JSON Schema of one fact (v0 lines still load; the v0 schema is kept for old files) |

## Council reports

Two rounds in which many AI models answered one brief about CamCraft work: [`docs/council/2026-12-06/`](../council/2026-12-06/council-report.md) (shift-left ideas, CamCraftLabs#5) and [`docs/velocity/2026-12-06/`](../velocity/2026-12-06/council-report.md) (velocity, CamCraftLabs#28). Each has the brief, every answer and the data. They are notes, not decisions; decisions are in [`docs/decisions/`](../decisions/README.md).
