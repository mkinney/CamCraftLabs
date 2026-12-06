# CamCraftLabs

Utilities and experiments for [CamCraft](https://github.com/NeoTech/Camcraft), a clean-room CAM system in Rust. Code here is proved first, then folded into CamCraft when it is useful.

Planned first contents:

- `nc-lint` ([`crates/nc-lint`](crates/nc-lint), rules in [`rules/`](rules)): check posted G-code against control dialect rules, and compare it with an independent interpreter ([Camcraft #5884](https://github.com/NeoTech/Camcraft/issues/5884)). Pilot results: [`docs/pilot-report.md`](docs/pilot-report.md).
- `kg-facts`: verified control facts (from control manuals, in our own words, with manual and page citations) as data that tests can use.

## Provenance

Everything in this repository comes from CamCraft or from public, citable sources. Nothing comes from other CAM software.

- **Posted programs and post scripts.** Every posted program (`.nc`) and every post script (`.cps`) named or tested here is CamCraft's own: the post scripts in [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts) and the programs that CamCraft posts from its own test cases and examples. CamCraft writes its post scripts clean-room; `.cps` is only the file extension that CamCraft uses. No post processor, posted program or other output of Autodesk Fusion, HSMWorks or any other CAM product is read, used or tested here.
- **Control facts.** Control facts come from the controls' published manuals and documentation (for behaviour only), written in our own words with the document and the page. No manual text and no manual is committed.
- **External tools.** GPL and LGPL tools (for example LinuxCNC `rs274`) run only as separate programs in test harnesses. Their code is not copied or linked.
- **Vendor names.** A product name appears here only to say what is excluded (for example in the clean-room filter of `kgf audit`), or as the name of a control that a fact describes.

## Rules

Read [AGENTS.md](AGENTS.md) before you contribute. In short: the CamCraft clean-room rules apply, code follows CamCraft's conventions so that it can move across as is, and nothing private is committed.

## Licence

Apache License 2.0, the same as CamCraft. See [LICENSE](LICENSE).
