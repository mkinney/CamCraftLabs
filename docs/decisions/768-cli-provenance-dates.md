---
issue: 768
summary: "Require real YYYY-MM-DD provenance dates at the translation CLI boundary"
---

## CamCraftLabs#768 - Translation command provenance dates

**Decided.** The `--date` argument of `apply` and `feedback` must be an ASCII
YYYY-MM-DD calendar date in years 0001 through 9999. Argument parsing rejects
other forms before source or memory access. Omission keeps today's local date.
Existing memory records retain their format and contents.

**Why.** These commands previously stored arbitrary strings as translation or
review provenance. An impossible date such as 2026-02-29 could therefore become
part of a saved record. One shared argument validator keeps both writers
consistent and gives a clear correction before any work starts.

**Dropped.** Accepting Python's compact and ISO week-date forms would introduce
multiple representations. Rejecting future dates would confuse validation with
verification of the caller's provenance claim. Migrating or rejecting existing
memory dates is outside this change.

**Cost to change.** Other accepted input forms would need normalization and CLI
tests. The memory schema, dependencies and reviewed state do not change. At
CamCraft fold-in, this standard-library-only validator and tests move with the
docs translation tooling; a draft CamCraft issue would request equivalent
provenance-date validation under its maintainer's review.
