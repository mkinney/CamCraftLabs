---
issue: 663
summary: "Postcheck validates every supplied machine limit before checking: finite ordered travel, finite nonnegative spindle/feed maxima, including direct Rust inputs; zero remains an enforced limit"
---

## Machine limits must be valid before a report can claim their coverage

**Decided.** `Limits::validate` checks units, finite ordered travel endpoints, and finite
nonnegative spindle/feed maxima. `Limits::from_json` calls it, and the public `check` entry
point calls it before reading the program. Invalid input returns `Error::Limits`, including
for an empty program. The CLI returns its existing input-error status (2); the browser API
returns its existing error response without a report. No schema or dependency is added.

**Why.** `Limits` has public fields and derives `Deserialize`. Rust callers can construct,
mutate or deserialize it without `from_json`. A NaN travel endpoint or spindle maximum
silently makes its comparison false, while the report still counts that limit as supplied.
An infinite upper bound can also disable the comparison. JSON loading previously checked
travel and units but accepted negative spindle/feed maxima. Invalid machine inputs must
not yield a report that appears to have checked the requested limits.

**Zero and missing values.** Zero maxima are allowed, and `[0, 0]` is an allowed travel range.
They constrain the program; they do not disable a check. `None` remains the way to omit a
limit. No machine-specific maximum or minimum is invented.

**Dropped.** Validation only in JSON parsing: direct callers bypass it. Private fields and
a new constructor-only API: unnecessary compatibility cost when checking at the boundary
protects current callers, including callers that mutate limits. Converting invalid values
to omitted limits: would silently remove a requested check.

**Verification.** Synthetic regressions cover NaN and both infinities in both endpoints of
each axis and each maximum, reversed ranges, unsupported units, negative maxima through
direct deserialization and JSON loading, zero limits that produce findings, and omitted
limits that do not. Browser API tests check that negative maxima return an input error
without findings. No manual text or machine data is used.

**Fold-in.** Keep this validation in CamCraft's `camcraft-postcheck` input boundary when
folding in the crate under #662; the existing dependency and fold-in plan in
[663-post-checker.md](663-post-checker.md) is unchanged. Remaining #663 work includes the
real interpreter/private-part runs, tool-table-dependent checks, control-fact gaps and
the CamCraft fold-in.
