---
issue: 1114
summary: "The full translated CamCraft guide (pilot/docs-full) is published under /docs/guide/ with the pilots' rules; English links and pictures go to CamCraft's GitHub files; the site's host list is not widened"
---

## CamCraftLabs#1114 - The full translated CamCraft guide on the Labs site

**Decided.** The site build renders every page under `pilot/docs-full/<lang>/{site,user-guide}/<lang>/` into static HTML
under `/docs/guide/` (details: [docs-guide-full.md](../docs-guide-full.md)). Each page keeps the rules of the pilot
previews ([768-docs-site.md](768-docs-site.md)): the work-in-progress banner first, "Suggest a change" last, robots
noindex, no picture or script from outside. The build stops when a page has no banner or footer, or one for another
page or language, or with other words than the translation memory of the run (`pilot/docs-full/memory`). It also stops
at a file that is neither a page nor a known file of the pipeline, so that no page is left out unseen. Each page says that it is our translation and not a page of the CamCraft project, shows the
"not natively reviewed" notice of its language, the English original and the CamCraft commit it was made from.

- The English original, the canonical link and every link to a page with no translation go to the file in CamCraft's
  repository on GitHub (`github.com/NeoTech/Camcraft/blob/main/...`), the address that the banner of tools/docs-i18n
  already names.
- Pictures are not copied into the Labs site: each is a link to the file in CamCraft's repository.
- `check_site.py` keeps its lists of allowed hosts. CamCraft's English website names hosts that are not on them (the
  sweep below), so the first real `pilot/docs-full` pages will fail the site build until a person adds those hosts.

**Why.** The GitHub file is the source that the translation was made from, and the address is sure: the published
CamCraft website is built at each release, and its address was not checked from here. Copying pictures would need
CamCraft's licence note on each, and the site's CSP shows no picture from outside anyway. The host lists are the
privacy check of the site; the docs-previews rule is that a person adds a new host, so this PR does not.

**Sweep.** All 75 pages of CamCraft's English `site/content` and `docs/user-guide` (main of 2026-12-23), each wrapped
in the banner, notice and footer of tools/docs-i18n, build and pass `docs_check.py` and `docs_full_check.py`. So do
the real pages of the eight `labs/docs-<lang>` branches of that day (600 pages in de, es, fr, ja, nl, ro, sv, zh-CN).
`check_site.py` names these hosts of the English text: ai.google.dev, aistudio.google.com, claude.com, cli.github.com,
code.claude.com, content.heidenhain.de, cursor.com, developers.openai.com, docs.ollama.com, dutchmancad.xyz,
ko-fi.com, modelcontextprotocol.io, ollama.com, platform.claude.com, platform.openai.com, support.apple.com,
www.amd.com, www.craftydevs.org, www.hwinfo.com, www.intel.com, www.memtest86.com, www.nvidia.com, www.ocbase.com,
www.richautocontroller.com; in text also `127.0.0.1` and one macOS home path (`~/Library`).

**Dropped.** Links to the published CamCraft website (`neotech.github.io/Camcraft`): a new host, and not checked.
Putting the guide pages into `docs_site.py`: CamCraftLabs#1108 changes that file at the same time. This build uses
the same checks of banner and footer (`docs_lib.py`). A committed list of CamCraft's English pages to tell a partial language: it would go stale with each CamCraft
change; the union of all languages is used instead.

**Cost to change.** Links to the published website: one function (`FullPage.english`, `page_link`) and a host in
`check_site.py`. The hosts: a person adds them to `DOCS_LINK_HOSTS` and `DOCS_TEXT_HOSTS` of `check_site.py`.
