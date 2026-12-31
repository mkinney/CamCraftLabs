---
issue: 1581
summary: "the plugins are tested with SolidCraft 0.77.0: the five lines of tools/solidcraft-cli/pin.env move to it, the texts that name the tested version follow the pin, each plugin's pending fragment names the new minimum and each plugin gains a fragment of its own"
---

## CamCraftLabs#1581 - Test the plugins with SolidCraft 0.77.0

**Decided.**

- `tools/solidcraft-cli/pin.env` moves from 0.76.0 to 0.77.0, the newest stable release (published
  2026-12-29). The five lines are the ones CamCraftLabs#1581 lists; each SHA-256 was checked against
  the digest the GitHub API lists for the v0.77.0 `solidcraft-cli` asset of that system before it was
  written. The CI, the install and package scripts and `min_host_version` of the plugins read this one
  file (CamCraftLabs#1338), so no other file names the version.
- The texts that name the version the plugins are tested with move with the pin: the web page's plugin
  section, the four release repositories' READMEs, Workshop pages and bug-report templates, and the
  machinability guide. The tests that hold those texts to the pin
  (`crates/plugin-release/tests/template/solidcraft_pin.rs`,
  `crates/plugin-release/tests/template/moldability_readme.rs`,
  `crates/machinability-web/tests/page_plugin.rs`,
  `release/solidcraft-machinability/test_readme.py`) then pass on the new pin.
- Each plugin's pending `1338-newest-solidcraft.md` fragment names 0.77.0 now, as the 0.76.0 move
  did: a fragment that waits for a release states the minimum the release will carry, and the pin can
  move before the release.
- Each plugin gains a fragment of its own, `1581-newest-solidcraft.md`: this release is tested with
  0.77.0.
- The comments, tests and decision files that say what SolidCraft 0.76.0 does stay as they are: they
  say where a fact was read, and updating them without reading 0.77.0's sources again would name a
  source that was not read. That is the listener cap of `crates/plugin-panel/src/kept_rows.rs`, the
  WIT provenance lines of the two `component/lists.rs`, the memory note of
  `crates/make-parametric-plugin/ci/corpus.json` (it names 0.74.0 to 0.76.0, and 0.77.0 was not
  measured), and `docs/plugins-window-test-four.md`.
- The web pages' design reader keeps its own SolidCraft engine commit
  (`crates/machinability-sc/Cargo.toml`), and nc2sc's texts keep their 0.67.0 minimum
  (`mkinney/nc2sc` holds its `min_host_version`), as in CamCraftLabs#1478 and CamCraftLabs#1552:
  neither reads the pin.

**Why.** The release's notes name no change to the plugin interface, and the tags back that:
`crates/craft-plugin` (its `src` and the three WIT directories `wit`, `wit-0.1` and `wit-host`) and
`apps/solidcraft-cli/src/plugin.rs` (the `plugin check` and `plugin test` commands) are
byte-identical between v0.76.0 and v0.77.0, as is `crates/engine/src/plugin.rs`. The one change in
`docs/plugins.md` rewords the folder-consent paragraph of the dialog ("a value filled in any other
way is not consent" joins the default and the stored form value); the rule it states is the same.
The script changes are additive: `inspect.measure` can give a short summary, which is asked for by a
new argument and the plugins call it with none, so the reply keeps its shape, and `run_script` can
keep its edits when a step that only reads fails, which no plugin calls (the `run_script` of
`crates/make-parametric-plugin/ci/coverage_check.py` is our own helper of that name). The release's
modelling changes (tangent sketches that move when a design opens, Fillet and Chamfer and Shell
fixes, the known limitations it lists) can move what a sequence sees; the CI lanes run the plugins on
0.77.0 and name any result a sequence expects differently. One result differs, and this pull request
mends it: in the `refused-corner-pin` sequence (CamCraftLabs#461) SolidCraft's fillet now answers
"the fillet is larger than the faces beside its edges allow: a rail leaves the face it rolls on (the
blend is larger than the faces allow, and adds material)" where 0.76.0 said only up to "allow". The
sequence names the new words verbatim; the assertion is as strong as it was. No test gets weaker:
every version text update keeps its test's assertion, and the tests read the pin.

**Dropped.** Updating the v0.76.0 provenance comments to v0.77.0: false provenance, the sources were
read at 0.76.0; the WIT trees are byte-identical, so nothing the code rests on moved. Moving
`machinability-sc`'s engine commit or nc2sc's texts: outside this issue, as CamCraftLabs#1478 and
CamCraftLabs#1552 kept them. One fragment replacing the four `1338-newest-solidcraft.md` ones: it
would delete files another issue added and lose the regime's words, and the pending fragments track
the pin until they ship.

**Cost to change.** If a CI lane meets a difference on 0.77.0, the mend rides on this pull request or
a follow-up that Refs CamCraftLabs#1581. Moving the pin to the next release is the same five lines
and the same texts; the fragments then move with it again until the release consumes them.
