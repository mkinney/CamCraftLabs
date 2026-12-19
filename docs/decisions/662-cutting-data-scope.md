---
issue: 662
summary: "Proposed source, applicability and machine-limit boundaries for the cutting-data scoping piece; implementation and schema remain open"
---

## CamCraftLabs#662 - Scope the sourced cutting-data model

**Decided.** Propose a first milling-only library/CLI with independently verified
source rows, explicit applicability and units, and visible machine-limit
breaches. Unread source leads cannot enter runtime data. This is a reviewable
scope, not a settled serialized schema or authorization of cutting values.
See [the scope](../cutting-data-scope.md).

**Why.** The repository has spindle/feed relations and project input checks but
no verified material/tool range dataset. A formula citation cannot establish a
cutting recommendation. Source applicability, redistribution and numeric
verification must be reviewed before publishing data or exposing suggestions.
No outside source was read or newly claimed as verified for this proposal.

**Dropped.** Guessing handbook ranges, deriving recommendations from the formula
alone, copying private tool libraries, silently selecting range midpoints or
clamping to machine limits. Automatic machine output, turning and geometry-
dependent chip-thinning models are outside the first proposed implementation.

**Cost to change.** Expanding the supported operations or introducing automatic
selection requires new source applicability, independent cases and a reviewed
contract. Changing this proposal now migrates no runtime data. The implementation
and fold-in remain outstanding; CamCraft's maintainer decides acceptance.
