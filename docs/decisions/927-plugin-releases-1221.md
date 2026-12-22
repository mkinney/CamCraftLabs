---
issue: 927
summary: "Moldability 0.3.2 and Machinability 0.4.1 (patches, no new check, no new SolidCraft permission)"
---

## CamCraftLabs#927 - Moldability 0.3.2 and Machinability 0.4.1

**Decided.** Both are patch steps: neither plugin gained a check since its last release (Moldability
0.3.1 from `1897e6e4`, Machinability 0.4.0 from `7f9aa5b5`). The `changelog.d/` entries move into the
new sections, dated 2026-12-21, which `publish.py` publishes as the release notes. The Machinability
section also names the source pages read in #589, which had no entry. The many text-catalog changes
of #711 keep the English texts, so Machinability has no line for them.

Manifest code and `package.sh` of both plugins are unchanged since those releases, so neither update
asks for a new permission. No other language is claimed.

**Why.** `publish.py` refuses a tag that is not the manifest's version, so each release needs its
version change on main first.
