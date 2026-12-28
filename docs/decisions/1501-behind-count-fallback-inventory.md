---
issue: 1501
summary: "The behind count takes the last known count when a page cannot be parsed, records the pages each source commit was compared for so a page the count never saw is never up to date, and the external-tools guide names the replaced tab icon and img-src 'self'"
---

## CamCraftLabs#1501 - The three points left by the reviews of #1495 and #1497

**Decided.**
- `tools/docs-i18n/behind.py count` takes the last known count with `--last` also when a page cannot be
  parsed: the `ValueError` of `segment.parse` and `mdbook.expand` (an underlined heading, front matter
  without an end, an include without an anchor) falls back like a `CountError`, so one bad English page
  does not stop the site build (`build.sh` runs with `set -e` and promises the last known count "when
  that cannot be done"). Without `--last` the count still ends with 1, as the nightly run sees it.
- The count file is format 2: each source commit records the pages it was compared for (`pages`).
  `scripts/site/docs_behind.py` answers `None` — "changes in English not counted yet" — for a page
  outside that list, so a page translated after the count, from a commit the count knows, is never shown
  as up to date (docs/decisions/1491-docs-behind.md: "never as up to date"). `read` refuses a count
  without the list, or with a changed page outside it.
- `tools/docs-i18n/behind.last.json` keeps its counted numbers and date; its `pages` lists are
  recomputed from the translation tree, the same grouping `count` uses, and the tree's source commits
  match the file's exactly. No new count against GitHub was made.
- `docs/tools/site-external-tools.md` names what the build also does to a tool page: the page's own tab
  icon is replaced with the Labs fox, and `'self'` is added to `img-src` of the page's
  Content-Security-Policy (CamCraftLabs#1494).

**Why.**
- The review of #1495 showed one edited page that the parser refuses stops the site job of every PR and
  every deploy of Labs until someone fixes it; of the 1,793 Markdown files of both projects the parser
  refused 71, all for YAML front matter. A test with an underlined heading shows the fallback, and the
  test without `--last` keeps the loud stop.
- The other review of #1495 showed that with the last known count, a page that was never counted but
  whose source commit is known is taken as unchanged (`state` returned `""`). The count stores only the
  pages that changed, so the inventory of compared pages is the only way to tell "compared and
  unchanged" from "never compared".
- The reviews of #1497 asked for the guide to name both changes the build makes to a tool page; #1497
  does not touch that file, so the line is fixed here.

**Dropped.**
- Skipping an unreadable page and counting the rest: the count would silently miss a page and every list
  would have to explain it; the whole count falls back to the last known one, which the site already
  shows with its date.
- A format-1 count still readable: a file without the inventory cannot tell an uncounted page from an
  unchanged one, so it would keep the very fault this issue removes; `read` refuses it instead. The
  committed file is regenerated, so nothing in the repository is format 1 any more.
- Re-running the count against GitHub for the regenerated file: it would bring in newer upstream commits
  and dates that are not this issue's; the `pages` lists are exactly what `count` computes from the
  tree, and the report of the file does not change.
- Putting the guide line in #1497's branch: the issue tracks the point here, and a line of a document
  is not a reason to touch a branch under review.

**Cost to change.**
- The fallback is one `except` in `main` of behind.py; dropping it again is one line and one test.
- The inventory is one key per source commit. A later format (for example a list per language) would
  need the same regeneration of behind.last.json, and one change each in `state` and `read` of
  docs_behind.py.
