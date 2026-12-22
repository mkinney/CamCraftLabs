---
issue: 994
summary: "the top bar lists G-code to SolidCraft and translations after the tools and before support; tools.toml may hold a tool with its own `url` and no page on the site; the site check tests those addresses are well-formed https and allows only their hosts; the index lists nc2sc with its one-line description"
---

## CamCraftLabs#994 - nc2sc and the translations in the top menu

**Decided.** The shared top bar (CamCraftLabs#427) lists two more links after the web tools and
before "support": `G-code to SolidCraft` and `translations`, in this order.

- **nc2sc is an outside tool.** It has its own repository and its own page
  (https://mkinney.github.io/nc2sc/), so `tools.toml` gains an optional `url`: a tool with it has no
  `row` and no folder on this site; the build never looks for its page here. The bar and the index
  link to the address with `rel="noopener"`, and the index carries its own one-line `desc`
  ("independent of Tangency Labs", as the nc2sc README says), because the description of a row tool
  comes from the README row. Its status comes from the issues that track it (#668).
- **The translations are a site page.** `docs/` (CamCraftLabs#768) is a `tools.toml` entry too
  (`id = "docs"`, no row): the bar links to it like any web tool, and the existing rule marks the
  docs pages as the current page.
- **The site check tests the address.** `check_site.py` fails when a `url` is not a well-formed
  https URL, and the pages may link to those addresses and name their hosts, and only those. Dropped:
  allowing a whole host pattern (any `*.github.io`), which would open the gate wider than the one
  address the issue names.
- **The phone fit needs no change.** The bar and the tool list already wrap (`flex-wrap: wrap`), so
  no label is cut at 360 px; a test now holds that.
