---
issue: 768
summary: "The translation pilots are static pages under /docs/ of the Labs site: banner first, Suggest a change last, noindex, canonical to the official page; stdlib Markdown renderer, no new dependency"
---

## CamCraftLabs#768 - Translated docs previews on the Labs site

**Decided.** The committed pages of the two pilots (`pilot/docs-i18n/pages`: 8 CamCraft user-guide pages;
`pilot/scbook`: 4 SolidCraft book pages; each in zh-CN, de, fr) are rendered by the site build into static HTML
under `/docs/`: `/docs/` (index), `/docs/<project>/`, `/docs/<project>/<lang>/` and
`/docs/<project>/<lang>/<page>/`, where `<page>` is the path below the project's docs folder without `.md`
(`guide/parameters`). That is the folder layout of tools/docs-i18n, so an address names the project, the language
and the official page, and stays the same as long as the official page keeps its path. Plus
`/docs/solidcraft/licence/` with the four licence files of `pilot/scbook`. The front page links `/docs/`. Details:
[docs/docs-previews.md](../docs-previews.md).

The owner's rules, and how each is held:

- Banner first, in the page's language and English, to the same official page ([comment](https://github.com/mkinney/CamCraftLabs/issues/768#issuecomment-7871710587)):
  the banner is the one that tools/docs-i18n wrote into the pilot page. The site build checks that it is the first
  thing of the page, that its English line is the tool's text with the official address of that very page, and that
  the other line is the banner of the pilot's translation memory with the same address; else the build stops.
  `docs_check.py` checks the HTML again.
- "Suggest a change" last, both links to Labs ([comment](https://github.com/mkinney/CamCraftLabs/issues/768#issuecomment-7871602564)):
  the pilot page's footer; the build stops when it is missing or names another page, language or source commit
  (the pilot's `check.json`), or when its text is not the one of the translation memory. The pages
  that the site adds (indexes, licences) get the same two links to the Labs form, in English.
- Unofficial, machine translated, not reviewed, not endorsed, licence notice kept, LICENSE-BRAND followed
  ([comment](https://github.com/mkinney/CamCraftLabs/issues/768#issuecomment-7871563322)): a notice in English under the
  banner of every page; for SolidCraft also "not affiliated with Tangency Labs" and a link to the licences and NOTICE.
  No SolidCraft or CamCraft logo, icon, colour or layout is used: the pages have the Labs look (site.css, the top bar).
- That pilot comment allows the pilot "inside Labs only"; the Labs site is Labs' own. No GitHub comment records an
  OK of the owner for publishing these pages on the site; this PR was asked for in a job brief. Merging it publishes
  them (the `pages` job of `ci.yml` deploys `main`), so the owner's merge is that OK.

**Why.** No new service: the pages are files of the build that the `pages` job already deploys. Search engines must
not show these pages in place of the official ones: robots `noindex` in each page and `X-Robots-Tag: noindex` for
`/docs/*` in `_headers`, and a canonical link to the official page (none on `/docs/`, which stands for two projects).

**Markdown renderer.** The repository has none: the site scripts and tools/docs-i18n use the Python standard
library only, and the Rust workspace has no Markdown crate. `scripts/site/docs_md.py` and `docs_inline.py` are a
small renderer after the CommonMark rules, cut down to what the pilot pages use (headings, paragraphs, lists, quotes,
tables, fenced code, links, emphasis). Every text is escaped; of raw HTML only the `<a id="x"></a>` anchors that
tools/docs-i18n writes get through, as ids. So no dependency is added.

**Pictures.** Never shown. Each `![]()`, `<img>` or `<video>` becomes a note with a link to the file on the official
site (docs.solidcraft.io for files of the SolidCraft book; GitHub otherwise). The site's CSP (`img-src 'self'`)
would block an outside picture, and copying the pictures would copy upstream files the pilot did not take. The
links were not opened from the build machine; they follow the book's layout (mdBook publishes the files of
`docs/book/src` under the same path).

**Links.** A link between pages goes to the translated page of the same language when the pilot has it (and the
`#part` exists on it), else to the official English page. So a reader never lands on a missing page.

**check_site.py.** Its host rules stay for the whole site. Under `docs/` the bare-name rule is off (the upstream text
is full of command and file names such as `solid.box`), and three short lists say which hosts links may go to, which
hosts the text may name, and the placeholder home folders of the install steps. A new host fails the build until a
person adds it.

**Dropped.**
- A Markdown library (`markdown`, `mistune`, `pulldown-cmark`): a new dependency for 36 pages, and each allows raw
  HTML unless configured, which is the thing to keep out.
- mdBook or Zola for these pages: a second site generator and a second look; the site is one Python build.
- Pictures copied into the site: upstream files that the pilot does not hold, and more to keep in sync.
- An `hreflang` alternate set: the pages are noindex, so search engines get nothing from it.
- Changing tools/docs-i18n or the pilot READMEs: other open PRs (#807, #817, #821) change those files. The pilot
  READMEs still say "not published"; they need a line once this PR is merged.

**Cost to change.** The addresses are the folder layout of tools/docs-i18n; a new layout (the `suffix` layout of
the Zola site) needs only `site_dir` in `docs_lib.py`. A new language needs its name in `LANGS` (`docs_lib.py`) and
`docs_check.py`. Taking the pages down is one line less in `build.sh` (and the front-page link). When the
translations move to the projects' own repositories, the footer links come from tools/docs-i18n `--target project`
and this site part is not needed.
