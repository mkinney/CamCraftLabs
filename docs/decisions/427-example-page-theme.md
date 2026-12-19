---
issue: 427
summary: "The example report pages follow the top bar's theme choice: the render --page style keys its dark sets on the data-theme the bar sets, as well as on the system setting; the Discord link waits for the owner's invite"
---

## CamCraftLabs#427 - the example report pages follow the top bar's theme choice

**Decided.** The machinability example report pages (`machinability render <part> --page`,
crates/machinability/src/page.rs) follow the shared top bar's light/dark button: the generated
style keys its dark sets on the `data-theme` attribute of `<html>` that the bar's script sets
before the first paint, as well as on the system setting (`prefers-color-scheme`). The dark set
applies when the system asks for dark and the visitor has not chosen Light
(`:root:not([data-theme="light"])`), or when the visitor chose Dark (`:root[data-theme="dark"]`);
the page variables and the picture variables (`--pic-*`) get the same treatment, so the colours
inside the report pictures follow the button. The page itself still has no script and keeps no
choice. The built pages are checked in headless Chrome by
crates/machinability-web/web/examples-theme-test.mjs, in the site CI job.

**Why.** PR #459 put the shared bar on every page and left one audit finding open: on the
machinability example pages the colours inside the report pictures still followed the system
setting, not the button. The bar sets `data-theme` on `<html>` (scripts/site/topbar.js); the
static page's style was keyed on `prefers-color-scheme` only, so its `--pic-*` variables stayed
on the system theme. The same attribute contract is already used by machinability web's
style.css (CamCraftLabs#270) and by the shared bar's style (scripts/site/topbar.css), with the
same dark palette, so the example pages match the rest of the site in both themes. Alone (no
attribute, the CLI's own output) the page still follows the system setting, so `render --page`
on its own is unchanged.

**Dropped.** Mapping the picture variables (`--pic-bg`, `--pic-ink`, ...) in topbar.css's
`html[data-labs-page]` block instead: the shared file would have to name machinability's
internal variables, the generator's own style would stay keyed on the system setting only, and a
page used outside the site would gain nothing. Giving the static page its own toggle script:
CamCraftLabs#270 keeps it script-free (its content security policy allows no script), and the
bar's script already sets the attribute. Adding the Discord link now: the repository has no
Discord invite URL (no Discord application exists yet, CamCraftLabs#44), and check_site.py
allows outside links to github.com only; the link and that check change together when the owner
provides an invite, so the link waits for the owner. The tool links of tools that have no web
page yet (moldability, nc-sim, review-tui, run sheet) need no decision here: the bar lists
every `web = true` tool of tools.toml from the one list, so each shows on every page when it
gets a page (moldability: CamCraftLabs#428).

**Cost to change.** If the site ever renames the attribute, the dark blocks of the generated
style, the tests in crates/machinability/tests/theme.rs and examples-theme-test.mjs change;
nothing else in the page keys on `data-theme`. When the owner provides a Discord invite, the
bar's partial and check_site.py's allowed hosts change together; this PR prepares nothing for
it, so that change stands on its own.
