<!-- provenance: how the full translated CamCraft guide (pilot/docs-full) is built into the Labs site (CamCraftLabs#1114); our own text. -->
# The full translated CamCraft guide on the Labs site (CamCraftLabs#1114)

The `labs/docs-<lang>` PRs of CamCraftLabs#768 translate all of CamCraft's documentation into
`pilot/docs-full/<lang>/site/<lang>/` (CamCraft's website, `site/content`) and
`pilot/docs-full/<lang>/user-guide/<lang>/` (`docs/user-guide`). The site build shows them under `/docs/guide/`, next to the pilot previews of
[docs-previews.md](docs-previews.md). Decision: [1114-docs-full.md](decisions/1114-docs-full.md).

| Address | What |
|---|---|
| `/docs/guide/` | start page: each language in its own name as a large link, then how many pages it has; the languages of the reader's browser first ([how](docs-previews.md#the-start-pages-camcraftlabs1336)) |
| `/docs/guide/<lang>/` | the contents of one language, in the order of the original |
| `/docs/guide/<lang>/site/<address>/` | a page of the website, at its Zola address (`guide/set-up/tools.md` -> `site/guide/set-up/tools/`, `guide/set-up/_index.md` -> `site/guide/set-up/`) |
| `/docs/guide/<lang>/user-guide/<page>/` | a page of `docs/user-guide` |

The guide is the first part of `/docs/`, with a link to each language, and the old addresses of the CamCraft pilot go on to its pages
([docs-previews.md](docs-previews.md#old-addresses-camcraftlabs1336)). Without `pilot/docs-full` the build writes nothing.

Beside the pages, a language has files of the pipeline that are no pages, and the build leaves them out:
`<lang>/REPORT.md`, `<lang>/site-check.json`, `<lang>/user-guide-check.json` and the `index.md` of each part (the
pipeline's own list of its pages). `pilot/docs-full/memory/<lang>/` is the translation memory. Any other file or
folder at these levels stops the build, because a page at a wrong place would be missing without a word.

## Build and test

`scripts/site/build.sh` runs `docs_full.py OUT --commit SHA` after `docs_site.py`, and `docs_full_check.py OUT` after
`docs_check.py`. Alone:

```sh
python3 -I scripts/site/docs_full.py target/site --commit "$(git rev-parse HEAD)"
python3 -I -m unittest discover -s scripts/site -p 'test_docs_full.py'
```

| File | Does |
|---|---|
| `scripts/site/docs_full_lib.py` | reads the pages: front matter, banner, notice, footer, order, where a link goes |
| `scripts/site/docs_full.py` | writes the pages and `docs/guide/guide.css` |
| `scripts/site/docs_full_parts.py` | what the pages share: the notice, the path, the amounts |
| `scripts/site/docs_start.py` | the start page, and the guide on `/docs/` |
| `scripts/site/docs_full_check.py` | checks what a guide page needs beyond `docs_check.py` |
| `scripts/site/docs_terms.py` | counts the shop terms with a source and writes the note |
| `scripts/site/docs_full_sample.py` | a small sample in the layout of `pilot/docs-full` for the tests, made with tools/docs-i18n's own banner, notice, footer and index |

When `pilot/docs-full` is in the repository, the tests build and check its real pages. The tests also build the committed pilot pages (CamCraft's user guide in 7 languages) in the `pilot/docs-full`
layout, and run `docs_check.py` (every link inside the site) and `docs_full_check.py` over all built pages.

## What each page has

- First the work-in-progress banner of the page (its language and English). The build stops when it is missing,
  names another page than the English original, or has other words than the translation memory.
- "This is CamCraft Labs' translation of CamCraft's documentation, not a page of the CamCraft project", with a link to
  the project.
- The notice "machine translation, not checked by a native speaker" in the page's language. tools/docs-i18n puts it
  at the start of a page while a segment is unreviewed; the build takes it out of the text into the head of the page.
  A page with no notice is reviewed and shows none; `docs_check.py` fails when the translation memory does not say so
  ([how](docs-previews.md#checks)). The notice is the text that the translation memory has for
  the language, or else the first quote that at least two pages share. Any other quote at the start of a page stays in
  the text. The start and contents pages say "No native speaker has reviewed it" only when every page has the notice.
- Its title once: from the front matter (website) or from its `# Title` (user guide). `docs_full_check.py` counts it.
- No Markdown or HTML mark shown as text: `docs_full_check.py` names each `**`, `<div>` and `<!--` outside code.
- When fewer than 50 shop terms of the language have a source in `data/glossary`: a note that says so, in the language
  and in English, also on the contents of the language (CamCraftLabs#1223). `scripts/site/docs_terms.py` has the rule and
  the number; the text is `scripts/site/terms.d/<lang>.txt`. The start page gives the count of each language. The
  language loses the note by itself when the glossary has enough; one that comes online with the note needs the file.
- When its English page has changed since the translation: a line under the banner that says so ([how](docs-previews.md#what-each-page-has)).
- The English original (the file in CamCraft's repository, also the canonical link) and the CamCraft commit that the
  page was translated from (`commit` of its footer links), with the name of the release when a file of
  `tools/docs-i18n/releases.d/` has that commit.
- Previous and next in the order of the contents, and a link to the contents.
- Last, the page's "Suggest a change" line. The build stops when its links do not open the Labs form for this page
  and language at one 40-digit commit, or its words are not those of the translation memory.
- `lang` on `<html>`. Japanese and Chinese name their own system fonts before `system-ui`, because the same code
  points have other glyphs in each. No script but on the start page; the contents wrap on a phone.

- The language switch (the same page in each language that has it, and the English original) above the text, and "Report a
  wrong translation" (CamCraftLabs#1108): a link beside the notice, and a flag after each text, as on the
  [pilot pages](docs-previews.md#what-each-page-has). `scripts/site/docs_report.py` makes them. A text of which the segment
  would be a guess has no flag. `docs_full_check.py` checks the switch and each link.

`/docs/review/` gets a table of the guide: for each language the pages, the reviewed segments and the open reports (from
the file of `--gh`; "not known" without it).

`docs_full.EXTRAS` is a list of functions `(page, same page in all languages) -> HTML` for more in the head of each page.
This build adds nothing to it.

## Order

The website follows Zola: a section's `_index.md` first, then its pages and subsections by `weight`, then by name.
The user guide has no menu, so its pages are in the order of the folder (by name). The website comes first.

## Links and pictures

- `@/path.md#part` and a relative address of a website page go to the translated page of the same language when it
  exists and has the `#part`; else to the English file on GitHub. When no language has the page of a relative address
  yet, its file name comes from the address: `x/_index.md` when a page below `x/` is known, else `x.md`. A link to a
  section of which no language has any page would get a wrong file name; CamCraft has no such link on 2026-12-23.
- A link of a user-guide page to another `docs/user-guide` or `site/content` page does the same; to any other file of
  the repository, it goes to the file on GitHub.
- Pictures are not copied: each becomes a note with a link to the file in CamCraft's repository
  (`site/static/...`), as on the pilot pages. CamCraft's ribbon icons (`{{ <icon name="..." /> }}`) are left out,
  and so is the frame of a before and after pair (`<div class="guide-pair">`): its two links stay.

## A language that is partly there

The full set of pages is every page that any language has. A language with fewer shows "Partly translated: N of M
pages" on its contents and on the start page, and lists the missing pages with a link to the English page. A missing
page is named by its place in CamCraft's docs (`guide/set-up/tools`), because the pages do not hold the English titles.
`/docs/` gives the same numbers for a language that lacks pages. When no language has any page of the website, or of the user guide, the pages say so.
When no language has one single page yet, the build cannot see that it is missing: Labs has no list of CamCraft's
English pages. So no page says that a language has "all pages": it gives the number, and the contents says that
CamCraft may have more.
