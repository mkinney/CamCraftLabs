# CamCraftLabs

Utilities and experiments for [CamCraft](https://github.com/NeoTech/Camcraft), a clean-room CAM system in Rust. Code here is proved first, then folded into CamCraft when it is useful.

Planned first contents:

- `nc-lint` ([`crates/nc-lint`](crates/nc-lint), rules in [`rules/`](rules)): check posted G-code against control dialect rules, and compare it with an independent interpreter ([Camcraft #5884](https://github.com/NeoTech/Camcraft/issues/5884)). Pilot results: [`docs/pilot-report.md`](docs/pilot-report.md).
- `kg-facts`: verified control facts (from control manuals, in our own words, with manual and page citations) as data that tests can use.

## Rules

Read [AGENTS.md](AGENTS.md) before you contribute. In short: the CamCraft clean-room rules apply, code follows CamCraft's conventions so that it can move across as is, and nothing private is committed.

## Licence

Apache License 2.0, the same as CamCraft. See [LICENSE](LICENSE).
