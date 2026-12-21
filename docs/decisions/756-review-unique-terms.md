---
issue: 756
summary: "Require unique product term keys before exporting review worksheets"
---

## CamCraftLabs#756 - Unique review term identities

**Decided.** Refuse repeated English term keys in the product glossary before
applying worksheet filters or opening the output file.

**Why.** Candidate lookup uses the term key. Repeating it with different meanings
can silently attach one candidate to two senses in a reviewer worksheet.

**Dropped.** Keeping the first row or validating only filtered rows would hide
ambiguity depending on source order or the chosen domain.

**Cost to change.** Supporting multiple senses per key would need a distinct
sense identity throughout candidate selection and review import. Fold this
validation and its synthetic regression into CamCraft with the exporter. No
schema columns or dependencies change.
