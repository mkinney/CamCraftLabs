---
issue: 1150
summary: "The translated CamCraft guide under docs/guide/, and no other page, may link the 24 hosts that CamCraft's English guide links, and may name 127.0.0.1 and one documented ~/Library file"
---

## CamCraftLabs#1150 - The hosts of CamCraft's own guide

**Decided.** `check_site.py` has three more lists, used only for files under `docs/guide/`:

- `GUIDE_LINK_HOSTS`: 24 hosts, exact names, https only, in `<a href>` links and in text.
- `127.0.0.1` in text, never as a link.
- `~/Library/Application Support/Claude/claude_desktop_config.json`, the whole path and only this one.

Every other page, `docs/` included, is checked as before. A host that is not on a list fails in the guide too.

**Why.** The guide is a translation of CamCraft's public pages, and those link the official pages of other products.
Each of the 24 hosts is in CamCraft's English `site/content` or `docs/user-guide` (compared at commit 1bb5cbfd), and so are
the loopback address (`guide/automate/ai.md`, `guide/automate/mcp.md`) and the path (`guide/automate/mcp.md`).
[1114-docs-full.md](1114-docs-full.md) left the hosts to a later change. A test builds the committed `pilot/docs-full`
and runs the check, so a new host fails in the PR that brings it.

**Dropped.** The hosts in `DOCS_LINK_HOSTS`: the preview pages do not need them. All of `~/Library/`: a real private path
could pass. Reading the hosts from the pages: a check that allows what it finds checks nothing.

**Cost to change.** A host is one entry in `GUIDE_LINK_HOSTS`.
