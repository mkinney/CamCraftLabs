---
issue: 337
summary: "machinability clean result: just \"No problems found.\" on the static page, the browser page and the plugin panel; the checks that ran in a closed \"What was checked (N checks)\" list; \"Not checked\" linked to the notes; the static page keeps one plain picture labelled \"The part\" (no dot legend); the analysis's `summary` field and the CLI text are unchanged"
---

## CamCraftLabs#337 - a clean result says just "No problems found."

**Decided.** A machinability report with no findings, on the static `render --page` page (the example pages of the site), the browser page and the SolidCraft plugin's panel, shows:

- the headline "**No problems found.**", alone, under the score and the setups line that already show above it;
- the checks that ran (the analysis's `checks`) in a closed "What was checked (17 checks)" list, one check per line: a `<details>` on the pages, a row that a click opens and closes in the panel;
- "Not checked" as a link to the notes (on the panel, which has no notes, the line names docs/machinability.md, section Limits);
- on the static page, **one plain picture of the part, labelled "The part"**, and no numbered-dot legend and no "second picture is the other corner" text. The browser page has no static pictures; it hides the finding filters, the findings list's help and the two lines of the 3D view's key that are about findings, and shows them again for the next part with findings.

A report with findings is unchanged. The analysis's `summary` field (the CLI text and markdown, the MCP reply) is unchanged too: it is a field others read, and the issue asks for the report pages and the panel only. The panel's old one-line text ("No problems found: this part is easy to make on a 3-axis mill.", from the CamCraftLabs#309 comment, which offered it as "one line such as") is replaced by the issue's wording.

**Why.** The issue text, <https://github.com/mkinney/CamCraftLabs/issues/337>, asks for the headline, the closed list of checks, "Not checked" as a link, the same change on all three surfaces, and for this file to say which of "no pictures" or "one plain picture" was chosen and why. One plain picture, because the static page is a file that is saved, mailed and opened later with no 3D view: the picture is the only thing on it that shows *which* part was checked, and a clean result is only trustworthy when the reader can see it is about the right part. It costs one SVG of the existing renderer (the iso view with no marked faces); with no dots, the dot legend and the second corner (there for faces the first view hides, of which there are none to show) have nothing to explain.

**Dropped.** No picture: a shorter page, but a clean report would then name the part only by its file name. Keeping both corners: the second one exists to show marked faces that the first hides, and a clean part has none. Changing `summary` to the short headline: it would change the CLI text and the MCP reply that the issue does not name, and the CLI-vs-page tests compare it.

**Cost to change.** Small. The static page is `crates/machinability/src/page.rs` (`clean`), the words are `summary::NO_PROBLEMS` and `summary::checks_label`, the browser page is `crates/machinability-web/web/clean.js`, and the panel is `crates/machinability-plugin/src/clean.rs`. Dropping the picture is one line in `page.rs` and the `<svg` count in `scripts/site/test_machinability_examples.py` and `crates/machinability/tests/clean_page.rs`.
