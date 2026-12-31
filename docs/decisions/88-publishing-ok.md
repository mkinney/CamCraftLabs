---
issue: 88
summary: "Publishing the evaluation pages on craftydevs.org under `camcraft/labs/` is OK'd by the repo owner; the CamCraft maintainer accepted the support page"
---

## CamCraftLabs#88 - publishing the evaluation pages

**Decided.** The repo owner OKs publishing Labs evaluation pages on craftydevs.org under `camcraft/labs/` (2026-12-07). The CamCraft maintainer has seen and accepted the support page the same evening. Each page keeps the banner "Labs evaluation build - not a released tool" and its build commit; `check_site.py` still enforces both. (Changed with [1614-page-lines.md](1614-page-lines.md): each page now has a line that is true for it in place of that banner.) A page joins the site when its tool is ready (`scripts/site/tools.toml`, `web = true`); no further OK per page.

**Why.** Labs is meant to produce tools people can use. Pages that wait for a per-page OK stayed local and unused.

**Dropped.** A separate OK for each page: it held up finished pages without a safety reason, because the banner, the check and the subtree-only deploy already bound what a page can say and where it goes.

**Cost to change.** Remove a page's folder on the host and set `web = false`; no code depends on a page being public.
