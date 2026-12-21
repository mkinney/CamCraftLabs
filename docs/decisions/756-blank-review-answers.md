---
issue: 756
summary: "Product worksheet exports always start with blank reviewer answers"
---

## CamCraftLabs#756 - Blank reviewer answers on export

**Decided.** Product review exports clear verdict, reviewer term, reviewer source
and reviewer note even when the product source TSV contains columns with those
names. Candidate provenance continues to come from the selected termbase row.

**Why.** These columns record a person's returned worksheet answers. Copying
source metadata into them can make a fresh worksheet appear already reviewed.

**Dropped.** Trusting arbitrary matching source columns to be reviewer answers.
The export command creates a new review; it does not resume a returned review.

**Cost to change.** Resuming reviews would need an explicit input path and
validation of reviewer provenance. No schema or dependency changes here.
