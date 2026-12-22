---
issue: 956
summary: "Moldability 0.3.3 and Machinability 0.4.2 (patches, no new check, no new SolidCraft permission)"
---

## CamCraftLabs#956 - Moldability 0.3.3 and Machinability 0.4.2

**Decided.** Both are patch steps: neither plugin gained a check since its last release (both built
from `52ecc17b`). The `changelog.d/` entries move into the new sections, dated 2026-12-21, which
`publish.py` publishes as the release notes. Both get the #668 cone-tip fix, so both are released.

The rubber part text entry (#912) was merged before `52ecc17b`, so 0.3.2 already contains it; its
notes did not name it. The 0.3.3 notes say so. The published 0.3.2 notes stay as they are.

No manifest code or `package.sh` of either plugin changed since those releases, so neither update
asks for a new permission. No other language is claimed.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so each release needs its
version change on main first.
