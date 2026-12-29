---
issue: 1552
summary: "the plugins are tested with SolidCraft 0.76.0: the five lines of tools/solidcraft-cli/pin.env move to it, the texts that name the tested version follow the pin, each plugin's pending fragment names the new minimum and each plugin gains a fragment of its own"
---

## CamCraftLabs#1552 - Test the plugins with SolidCraft 0.76.0

**Decided.**

- `tools/solidcraft-cli/pin.env` moves from 0.75.0 to 0.76.0, the newest stable release (published
  2026-12-28). The five lines are the ones CamCraftLabs#1552 lists; each SHA-256 was checked against
  the digest the GitHub API lists for the v0.76.0 asset of that system before it was written. The CI,
  the install and package scripts and `min_host_version` of the plugins read this one file
  (CamCraftLabs#1338), so no other file names the version.
- The texts that name the version the plugins are tested with move with the pin: the web page's
  plugin section, the four release repositories' READMEs, Workshop pages and bug-report templates,
  and the machinability guide. The tests that hold those texts to the pin
  (`crates/plugin-release/tests/template/solidcraft_pin.rs`,
  `crates/plugin-release/tests/template/moldability_readme.rs`,
  `crates/machinability-web/tests/page_plugin.rs`,
  `release/solidcraft-machinability/test_readme.py`) then pass on the new pin.
- Each plugin's pending `1338-newest-solidcraft.md` fragment names 0.76.0 now, as the 0.75.0 move
  did: a fragment that waits for a release states the minimum the release will carry, and the pin can
  move before the release.
- Each plugin gains a fragment of its own, `1552-newest-solidcraft.md`: this release is tested with
  0.76.0.
- The comments, tests and decision files that say what SolidCraft 0.75.0 does stay as they are: they
  say where a fact was read, and updating them without reading 0.76.0's sources again would name a
  source that was not read.
- The web pages' design reader keeps its own SolidCraft engine commit
  (`crates/machinability-sc/Cargo.toml`), and nc2sc's texts keep their 0.67.0 minimum
  (`mkinney/nc2sc` holds its `min_host_version`), as in CamCraftLabs#1478: neither reads the pin.

**Why.** The release's notes name no change a plugin sees, and the tags back that: `docs/plugins.md`,
`apps/solidcraft-cli/src/plugin.rs` (the `plugin check` and `plugin test` commands) and the three
plugin WIT files (`crates/craft-plugin/wit`, `wit-0.1`, `wit-host`) are byte-identical between
v0.75.0 and v0.76.0. `crates/engine/src/plugin.rs` differs only in the importer's evaluation cache:
a design checked after another one shares the cache, an internal speed-up with the same answers. The
new app ID (`io.tangencylabs.solidcraft`) is referenced only where it is already right: the Flatpak
log path in the release README (`release/solidcraft-machinability/repo/README.md`) and the
getting-started guides in `pilot/scbook`. The gone `solvecraft-cli` and `SOLVECRAFT_*` names are
referenced nowhere in this repository. So no code changes, and no test gets weaker: every version
text update keeps its test's assertion, and the tests read the pin. What the release does change is
modelling behaviour (a fillet refused where 0.75.0 came out too thin, Shell and Offset Face fixes,
and the known limitations it lists); the CI lanes run the plugins on 0.76.0 and name any result a
sequence expects differently.

**Dropped.** One fragment replacing the four `1338-newest-solidcraft.md` ones: it would delete files
another issue added and lose the regime's words, and the pending fragments track the pin until they
ship. Updating the v0.75.0 comments to v0.76.0: false provenance, the sources were read at 0.75.0.
Moving `machinability-sc`'s engine commit or nc2sc's texts: outside this issue, as CamCraftLabs#1478
kept them.

**Cost to change.** If a CI lane meets a difference on 0.76.0, the mend rides on this pull request
or a follow-up that Refs CamCraftLabs#1552. Moving the pin to the next release is the same five
lines and the same texts; the fragments then move with it again until the release consumes them.
