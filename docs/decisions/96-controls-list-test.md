---
issue: 96
summary: "nc-lint web controls test: the picker list is derived from the engine's built-in rule sets and asserted equal to it, instead of a hardcoded six-id list, so a new set is covered the day it lands"
---

## CamCraftLabs#96 - item 2: the picker test derives its list instead of naming the sets

**Decided.** `controls_list_has_every_builtin_rule_set` (`crates/nclint-web/tests/report.rs`) now derives the expected control ids from `camcraft_nclint::RuleSet::builtin_controls()`, the engine's own list of built-in rule sets, and asserts that the picker list — `nclint_web::report::controls_json()`, the JSON that `web/app.js` fills the control picker with — equals them: the same ids in the same order (the list is documented as "in id order"), and every entry keeps its non-empty title. The hardcoded list of six control ids is gone.

**Why.** The hardcoded list kept drifting from the engine's sets: it names six ids; the issue expected eight ("adds `grblhal` and `sinumerik-840d`"); the deployed page had nine by 2026-12-07 (the check recorded on the issue); and the engine ships eleven today, since CamCraftLabs#9 added Heidenhain TNC ISO and Sinumerik 810M. A derived list cannot drift: a new built-in set is covered the day it lands, and the test still fails if the page ever drops, reorders or duplicates one, because `controls_json()` is the only place the picker list is built. The issue's note of 2026-12-07 asked for a test that names "all built-in sets, whatever their number"; deriving is what keeps that true.

**Dropped.**

- Naming the sets in the test (the issue's first wording): correct at eleven today, stale at the twelfth — the drift this item exists to remove.
- Deriving from the rule files on disk instead: the engine's side of that drift is already covered (the nc-lint fold-in test compares the rule files, the JSON mirrors and the built-in list), and the web test should lean on the engine's public list, not on the repository layout.
- Touching `web/test.mjs`: it tests the built page through Node (CamCraftLabs#27) and keeps its own list; item 3 of this issue (the optional headless-browser smoke test) is where a page-level list check belongs, and it is out of scope here.

**Cost to change.** Low: one test body. If the picker should ever offer a subset of the built-in sets, that is a product decision; the test would name the subset, and `controls_json()` would carry the filter it enforces.
