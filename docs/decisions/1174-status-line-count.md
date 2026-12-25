---
issue: 1174
summary: "docs-i18n tests count the status lines of a language, not each place where its tag and a colon occur"
---

## CamCraftLabs#1174 - The status test fails when the fixture commit id ends in "de"

**Decided.** The test counts the lines of the `status` output that start with `de:`. The output itself does not change.

**Why.** The first line of the output has the short commit id and a colon. The id of the test repository changes with each run, so about 1 run in 256 has an id that ends in `de`, and the text `de:` is then there two times.

**Dropped.** Fixed commit dates in the fixture: the id is then always the same, but the count stays wrong. A different first line of `status`: people read it, and it is not at fault.

**Cost to change.** One helper in `tools/docs-i18n/tests/test_repeated_languages.py`.
