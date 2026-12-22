---
issue: 663
summary: "Haas G72 word warnings use independently collected rule fragments"
---

## CamCraftLabs#663 - Haas bolt-line words and additive rule files

**Decided.** Warn when a Haas NGC mill G72 block lacks I or L. The stored
page-checked facts cite the Haas Mill Operator's Manual, Next Generation
Control, 96-8210, Rev V (2025-12), PDF p. 402. In our words, I gives the distance
between holes and L gives the hole count. These facts specify no alarm, so
the findings are warnings. This checks same-block presence only; zero,
negative and fractional values count as present. Expression blocks remain
unevaluated and G72 motion remains unfollowed.

**Why.** This extends cited coverage without interpreting geometry or guessing
numeric limits. Following CamCraftLabs#695, each new check can add its own
`crates/camcraft-postcheck/bindings/rules/<name>.json` file without editing a
shared binding list. The existing standard-library collector embeds files
in filename order, after the base binding's rules. A fragment has only
`control` and a nonempty `rules` array using the existing Rule schema.
Unknown fields, unknown controls, malformed rules and malformed codes are
errors that name the fragment, including when it targets another built-in
control. A code is G or M and a number with at most one decimal, including
the `planes` of a compensation-plane rule. Required-word rules (`needed: true`)
must have a nonempty `codes` list; otherwise the requirement would silently
do nothing. Unscoped word-value limits remain allowed. A fragment
cannot override behaviour settings. Every word rule now matches a code as
written, as the I/O rules do: `G71.99` and `G72.01` are not G72. Existing citation verification covers the
assembled binding. `Binding::from_json` still loads exactly its supplied JSON.

**Dropped.** Editing the shared Haas list for every check conflicts with the
repository layout rule. Migrating all existing bindings is unnecessary here.
Runtime discovery would make library and browser results depend on local
files; compiled collection keeps their rules identical. No new dependency,
manual text, GPL/LGPL code or external interpreter is added.

**Cost to change.** Preserve base-rule ordering, fragment ordering and explicit
custom-binding behaviour when changing collection. A future fragment format
change needs matching loader, documentation and regression changes. Numeric
limits or hole simulation need their own cited facts and tests.

**Fold-in plan.** Target CamCraft test tooling with `camcraft-postcheck` and
its existing dependencies. Carry its build script, rule fragments and the
standard-library `build-support/collect.rs` helper. Draft CamCraft issue:
"Import cited Haas G72 I/L presence warnings and independent binding-rule
collection from CamCraftLabs#663." CamCraft's maintainer chooses the final
layout and dependencies. Broader control-fact coverage, the external rs274
comparison and private test-part runs remain on CamCraftLabs#663.
