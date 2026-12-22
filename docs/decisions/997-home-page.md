---
issue: 997
summary: "The Labs home page lists tools by plain name and plugin release tags; status evidence moves to status/"
---

## CamCraftLabs#997 - a home page for visitors

**Decided.** The site's `index.html` is a page for visitors: seven groups (check G-code, G-code to a model, check
a part, SolidCraft plugins, formulas, docs in your language, support), each entry a plain name, one line and a
link, from one file per entry in `scripts/site/home.d/`. A plugin links the repository that its README names for
downloads (`release/solidcraft-<name>/repo/README.md`, the "latest release" link) and shows the tag of that
repository's latest release, which `fetch_gh.py` reads with `gh release view` at build time; a plugin with no
release shows no version, never a typed one. The docs line names each language that has translated pages
(`docs_lib.collect`). The evaluation notice is one short line at the top, the build commit is shown with its first
12 characters at the bottom, and `check_site.py` accepts a short commit only when it is a prefix of at least
7 characters of the full one. The computed status and its evidence (issue and PR numbers, open "Done means"
items) move unchanged to `status/`, linked from the home page; its rules (CamCraftLabs#88, `status.py`) stay.
`home.py --check` fails the build when a web tool of the registry, a plugin with a release folder or a docs
language is missing from the home page.

**Why.** The owner's issue: the old index named crates, showed more than 40 PR numbers and a 40-digit commit
before anything useful, and did not list nc2sc, the plugins, Romanian or Japanese.

**Dropped.** A version typed into the entry (goes stale). A status page with no link from the home page (the
evidence must stay public). Calling the Workshop for plugin versions (no plugin README links a Workshop page yet,
and `check_site.py` allows links to github.com only).

**Cost to change.** Another group or entry is one file in `home.d/` and a line in `home.GROUPS`. A plugin that
moves to the Workshop needs its README link and `plugin_repo()` to follow it, and the Workshop host added to the
allowed links of `check_site.py`.
