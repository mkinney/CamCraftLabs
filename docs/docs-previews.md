<!-- provenance: how the translated docs previews are built into the Labs site (CamCraftLabs#768); our own text. -->
# Translated docs previews on the Labs site (CamCraftLabs#768)

The pages of the two translation pilots are on the evaluation site as static HTML, next to the tools, so that readers of
these languages can find mistakes. They are unofficial, machine translated and not reviewed. Decisions:
[768-docs-site.md](decisions/768-docs-site.md).

| Address | What |
|---|---|
| `/docs/` | the start page: the [full CamCraft guide](docs-guide-full.md) with its languages, then the pages of the SolidCraft book, then what this is; the front page links it |
| `/docs/camcraft/`, `/docs/solidcraft/` | each pilot's `index.md`: the pages of every language (CamCraft: see "Old addresses") |
| `/docs/<project>/<lang>/` | the pages of one language |
| `/docs/camcraft/<lang>/<page>/` | a page of CamCraft's `docs/user-guide` (`work-origin.md` -> `/docs/camcraft/de/work-origin/`) |
| `/docs/solidcraft/<lang>/<page>/` | a page of the SolidCraft book (`guide/parameters.md` -> `/docs/solidcraft/fr/guide/parameters/`) |
| `/docs/review/` | for reviewers: for each language the pages, the segments that a native speaker reviewed and the open reports; also for the [full guide](docs-guide-full.md) ([1108](decisions/1108-report-translation.md)) |
| `/docs/glossary/` | the shop-term glossary, one column per chosen language ([glossary-page.md](glossary-page.md)) |
| `/docs/solidcraft/licence/` | NOTICE, LICENSE-MIT, LICENSE-APACHE and LICENSE-BRAND of `pilot/scbook`, linked from each SolidCraft page |

### Old addresses (CamCraftLabs#1336)

The full guide has each page of the CamCraft pilot. So `/docs/camcraft/<lang>/<page>/` holds a small page that sends the
browser on to `/docs/guide/<lang>/user-guide/<page>/` (`http-equiv="refresh"`: no script and no rule of the server) and
links it. `/docs/camcraft/<lang>/` and `/docs/camcraft/` go on to `/docs/guide/<lang>/` and `/docs/guide/`. A `#part` of an
old address is lost on the way. For a browser that does not go on, each of these pages says in its language and in English that
no native speaker has reviewed the translation (CamCraftLabs#1346). `docs_full.py` does this page by page (`docs_moved.py`): a pilot page that the guide lacks
stays, and stays in the lists of `/docs/` and `/docs/review/`.

### The start pages (CamCraftLabs#1336)

`/docs/` and `/docs/guide/` have the English warning on top, a line that says unofficial and not reviewed, then the languages as
large links (at least 44 px); below them the full "Unofficial" notice and the warning in the other languages. `docs-lang.js` puts the languages of the reader's browser first
(`navigator.languages`) and moves the warning in the first of them to the top. It opens no page, stores nothing and
sends nothing. Without scripts the pages are complete, in the order of `LANGS`.

Languages: zh-CN, de, fr. The sources are the committed pages: `pilot/docs-i18n/pages` (8 pages) and `pilot/scbook`
(4 pages), made by [tools/docs-i18n](../tools/docs-i18n/README.md). The site build translates nothing. It
reads the English pages from the public repositories of CamCraft and SolidCraft, only to compare them (CamCraftLabs#1491).

## Build

`scripts/site/build.sh` runs `python3 -I scripts/site/docs_site.py OUT --commit SHA` after the other pages and before
the top bar, and `python3 -I scripts/site/docs_check.py OUT` at the end. Alone:

```sh
python3 -I scripts/site/docs_site.py target/docs-only --commit "$(git rev-parse HEAD)"
python3 -I -m unittest discover -s scripts/site -p 'test_docs_*.py'
```

| File | Does |
|---|---|
| `scripts/site/docs_md.py`, `docs_inline.py` | Markdown to HTML, Python standard library only (no new dependency) |
| `scripts/site/docs_lib.py` | the projects, the official addresses, banner and footer, where a link goes |
| `scripts/site/docs_site.py` | writes the pages and `docs/docs.css` |
| `scripts/site/docs_report.py` | the language switch, the "Report a wrong translation" links and `/docs/review/`; `--gh FILE` of `docs_site.py` (the file of `fetch_gh.py`) gives the open reports, and without it they are "not known" |
| `scripts/site/docs_start.py`, `docs-lang.js` | the guide on top of `/docs/`, and `/docs/guide/`; the languages of the reader's browser first |
| `scripts/site/docs_moved.py` | the old addresses of the CamCraft pilot |
| `scripts/site/docs_reviewed.py` | the line "not natively reviewed", or the day when a native speaker had read the page: the second line, and the check of both |
| `scripts/site/docs_behind.py` | the notice that the English page has changed, and the numbers of each language, from the count of [behind.py](../tools/docs-i18n/README.md#after-a-camcraft-release-refresh-the-pages); alone it checks both on the built site |
| `scripts/site/docs_check.py` | checks the output |
| `scripts/site/docs-phone-test.mjs` | opens pages of the built site in headless Chrome at 360 px with scripts off: no sideways scrolling, the switch and the report links in view and large enough to tap, no flag in a copied text. With `docs-start-look.mjs`: the home page, `/docs/` and `/docs/guide/` at 360 and 1200 px in light and dark (on the phone links of 44 px; contrast 7:1 on the docs pages), the languages of four browsers first, and the old addresses. With `docs-behind-look.mjs`: a page with the notice that its English page has changed, in the same sizes and colours. CI keeps its pictures (`docs-phone-screenshots`) |

## What each page has

- **First**, the work-in-progress banner of the pilot page, in the page's language and English, with a link to the same
  page of the official docs (the index: to both projects' docs). The build stops when a pilot page has no banner, one
  that names another page or has no English line, or one whose other line is not the text of the pilot's translation
  memory (`memory/<lang>/*.jsonl`): so the warning cannot get lost and leave only the link.
- Under it (on the start pages below the languages), in English: unofficial, a machine translation, not reviewed, the English page is right; for SolidCraft
  "not affiliated with Tangency Labs", the licence (MIT OR Apache-2.0) and a link to the licences and notices.
- When its English page has changed since: one line under the banner, in the page's language, with a link to the English text
  that was compared (CamCraftLabs#1491). A page whose changed text is a safety warning has a stronger line. `/docs/` and
  `/docs/guide/` have for each language how many pages are behind and the date of the English text. When GitHub does not
  answer during the build, both come from the last known count, with its date.
- A language switch: the same page in each language that has it, and the official English page.
- Beside the machine translation notice "Report a wrong translation", and a flag (⚑) after each text. They are plain
  links to an issue form of Labs with the page and the language (a flag: also the segment) filled in, so they need no
  script. A flag is not selected with the text, and it stands after a heading, not in it. [How such a report is handled](../tools/docs-i18n/README.md#report-a-wrong-translation).
- **Last**, "Suggest a change": the pilot page's two links to the Labs issue form (`docs-feedback`). The build stops
  when a page has none, or when a field of a link (form, title, page, language) is not the one that tools/docs-i18n
  writes for that page, or its commit is not the one of the English pages that the pilot translated (`commit` of the
  pilot's `check.json`), or when its text is not the one of the translation memory. Index and licence pages
  get the same two links, in English.
- `<meta name="robots" content="noindex">`, and `X-Robots-Tag: noindex` for `/docs/*` (`scripts/site/pages_headers`).
- A canonical link to the official page (CamCraft: the file on GitHub; SolidCraft: docs.solidcraft.io). `/docs/` has
  none: it stands for two projects.
- `lang` on `<html>`, and on each line in another language. System fonts only; Chinese takes the system's (PingFang
  SC, Microsoft YaHei, Noto Sans CJK SC). Tables and code scroll sideways on a phone.

## Links, pictures, HTML

- A link to another page goes to the translated page of the same language when the pilot has it (and has the
  `#part`, if any), else to the official English page. A link to another file of the repository goes to it on GitHub
  (CamCraft) or on docs.solidcraft.io (files of the book) or GitHub (SolidCraft, outside the book).
- Pictures and videos are never shown: each becomes a note with a link to the file on the official site. The CSP of
  the site (`img-src 'self'`) would block them anyway.
- Everything is escaped. Of raw HTML only `<a id="x"></a>` (the anchors that tools/docs-i18n writes) becomes an id;
  a block of `<img>`/`<video>` tags becomes the picture note; any other tag is shown as text. Links are https only.
- But for `docs-lang.js` on the start pages, no script of their own. No script, font, picture or style from outside; the site's CSP is unchanged.

## Checks

`docs_check.py`: on every page under `docs/`, the banner first and the footer last (on a translated page also: the
banner has words in both languages and the canonical link, and the footer names this page and language), noindex,
canonical (but `/docs/`), `lang`, no `<img>`, `<video>`, frame, form, inline style or event handler in the page, no
script but the top bar's (the start pages: also `docs-lang.js`), and every link inside the site goes to a page that exists and to an id on it.
It also fails when a translated page is without the line "not natively reviewed" in its language (an old address: also in
English; the contents of a language: in English). Only when the translation memory says that a native
speaker reviewed each segment that the page shows, the build writes the line "Read by a native speaker" with the day instead, and
the day in `<meta name="labs-native-review">` (CamCraftLabs#1718). A page that has neither line lost its notice (CamCraftLabs#1346). `check_site.py` keeps its privacy check
on `docs/` with three lists of its own: the hosts that links may go to (`DOCS_LINK_HOSTS`), the hosts that the text
may name (`DOCS_TEXT_HOSTS`, the hosts in the upstream text and the licences) and the placeholder home folders of the
install steps (`/home/USER`, `~/.`). A new host in a later pilot fails the build until a person adds it there.
The full guide under `docs/guide/` has three more lists (`GUIDE_LINK_HOSTS`, `GUIDE_TEXT_HOSTS`, `GUIDE_HOME_PATH`): what
CamCraft's own English guide links and names. No other page may use them.

## A page that a native speaker has read

Beside "Got suggestions?" each translated page has the link "I have read this page, it is good" (`scripts/site/suggest.py`).
It opens the same [form](../.github/ISSUE_TEMPLATE/translation-feedback.yml) with the text `page reviewed`, the language, the
page and its version: the Labs commit that the page was built from. The page itself sends nothing.

What we do with such an issue, when the reader says "Yes" to "Is this your native language?" (else we ask on the issue):

1. Mark the page, with the address and the version of the issue and the day of the issue:

   ```sh
   python3 -I tools/docs-i18n/page_read.py docs/guide/fi/site/guide/ --version SHA --issue 1745 --date 2027-01-02 --repo ../Camcraft
   ```

   Each segment of the page whose English text and translation are still those of that version gets `"reviewed": "yes"` and
   the day in the translation memory. A segment that changed since then does not: the reader has not seen it. The command
   prints those, so that we can ask the reader, and the description in the front matter, which our page does not show.
   A segment that other pages have too is one record, so it is reviewed on all of them.
2. Build the pages again ([how](../tools/docs-i18n/README.md#run)), at the commit that they have now. A page with every
   segment reviewed has the line "Read by a native speaker" with the last of the days, in its language, in the place of "not
   natively reviewed". The words are in `pilot/docs-full/memory/<lang>/read.jsonl`; a new language needs them too.
   The box "Unofficial" of `/docs/` and `/docs/review/` then says no longer that no one has reviewed the pages. It says, in
   English and in each language with a page that was read, that a page which no native speaker has checked says so at its start
   (`box` in `docs_reviewed.py`; the words are in the same file, and no native speaker has reviewed them).
3. The pull request says `Fixes #N`, and no page, file or comment names the reader without their yes.

A segment whose English text changes later loses the mark by itself: the memory finds a segment by its English text, so the new
text starts as not reviewed, and the page has the line "not natively reviewed" again.

## Add a language or a page

Commit the pilot pages (tools/docs-i18n `build --target labs`); the next build of `main` publishes them. A new
language needs its name in `LANGS` of `docs_lib.py` (`test_docs_languages.py` and the build fail otherwise), a place in
`RTL` there when it is written from right to left, and the label of the report link in
`tools/docs-i18n/report.d/<lang>.txt` (else the label is English). A new project
needs a `Project` in `docs_lib.py`.
