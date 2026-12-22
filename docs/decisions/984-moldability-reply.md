---
issue: 984
summary: "Version the Moldability reply for plugin callers"
---

## CamCraftLabs#984 - Moldability reply schema

**Decided.** Start schema 1 on check and fix replies, including normal refusals.
Document the stable field subset separately from display wording and incidental
settings. Expose measured/limit strings already held by findings. Fix builders
are native code shared with the Wasm entry so contract tests cover both forms.

**Why.** MoldCraft and other callers need stable identifiers, verdicts and
measurements without parsing panel text. Missing approval must be discovered
before a plugin call: SolidCraft 0.68.0 command failure aborts its caller.

**Dropped.** Treating the plugin version as the schema; parsing human text;
automatically granting permissions in a caller example. No new dependency.

**Cost to change.** Incompatible fields require a schema bump, revised contract
tests, documentation and a changelog fragment. Existing 0.3.3 replies have no
schema and must be rejected by callers requiring this contract. No change to
geometry, severity or acceptance rules is made.
