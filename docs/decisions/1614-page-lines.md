---
issue: 1614
summary: "Each page of the Labs site says in one line what is true for it, from one table (sitelib.LINES); the short build commit stands at the end of every page and links the whole one"
---

## CamCraftLabs#1614 - What each page of the site says about itself

**Decided.** The line "Labs evaluation build - not a released tool" is gone. `LINES` in `scripts/site/sitelib.py`
gives each page its line: a released plugin, an early version, or none for a page that is no tool or has its own
notice. "Results can be wrong, so check them." stays on every tool page, and `check_site.py` fails a page whose line
is missing or is not its own, a page without an entry, and the old words. Every page ends with the build commit: 8
letters that link the whole one. This replaces the banner of
[88-evaluation-site.md](88-evaluation-site.md) and of [88-publishing-ok.md](88-publishing-ok.md): the repo owner said on
2026-12-30 that the old words are no longer accurate. The publishing OK itself stays as it is; what bounds a page now is
its own true line, the check and the subtree-only deploy.

**Why.** Machinability, Moldability and other plugins have releases, and the home page, the plugins, the status and the
glossary are no tools, so one line for all pages was false on most of them (the table is in CamCraftLabs#1614).

**Dropped.** A version number in a line: it gets old with the next release. The whole commit in the text: it is the
longest word on a phone. The link holds it, so the wait step of the deploy ([1016-deploy-wait.md](1016-deploy-wait.md))
still finds it on `status/`.

**Cost to change.** One entry of `LINES`. A page that becomes a released tool changes its entry; a test compares each
"is released" with the plugins that are published.
