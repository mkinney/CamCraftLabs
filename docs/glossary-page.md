<!-- provenance: how the glossary page of the Labs site is made and how its feedback is read (CamCraftLabs#1225); our own text. -->
# The glossary page (CamCraftLabs#1225)

`/docs/glossary/` shows [data/glossary](../data/glossary/README.md): one row per term, one column per language that the
reader chooses. `?lang=sv,nl` in the address chooses the languages; without it the page takes those of the last visit.

Every term is there. A term that has no word in any language yet is *open*: the text at the top counts the open terms,
a box shows only them, and a reader suggests a word in the same way as for the others (CamCraftLabs#1243).

```sh
python3 -I scripts/site/docs_site.py OUT --commit "$(git rev-parse HEAD)"
python3 -I scripts/site/glossary_page.py OUT --commit "$(git rev-parse HEAD)"
python3 -I scripts/site/glossary_page.py --check OUT
```

| File | Does |
|---|---|
| `scripts/site/glossary_data.py` | joins the files (with `termbase.py`), grades each word, leaves out the sources that may not be shown |
| `scripts/site/glossary_page.py` | writes the page and the links to it from `/docs/`, `/docs/review/` and the pages of each guide; `--check` checks them |
| `scripts/site/glossary.js`, `glossary.css` | the table, the search, the marks |
| `scripts/site/glossary-test.mjs` | the page in headless Chrome at 390 and 1200 px, light and dark; CI keeps the pictures (`glossary-screenshots`) |
| `scripts/site/suggest.py` | the button "Got suggestions?" and its link |
| `scripts/glossary/suggestions.py` | reads an issue of that button; `suggestion_form.py` checks its text, `suggestion_langs.py` knows the languages, `suggestion_thanks.py` thanks |
| `scripts/glossary/page_feedback.py` | reads a reader's feedback into review rows |

| Sign | Means |
|---|---|
| ★ | a native reader confirmed the word, or gave it |
| ● | `high` or `medium`: a book, termbase, maker's manual or reviewed catalog of a program |
| ◐ | `low`, a label of a program, or a word that a native reader doubted |
| ○ | an AI model only |

The share on a language's button counts the terms with ★ or ●.

## Feedback of a reader

The page sends nothing. The reader's marks stay in the browser until the reader pastes the text somewhere or opens the
issue form (a long list becomes several links). To read such a text:

```sh
python3 -I scripts/glossary/page_feedback.py --date 2026-12-24 feedback.txt
```

It prints the rows for `data/glossary/<lang>-review.tsv` (terms of the products: `<lang>-products-review.tsv`), which
`termbase.py` reads as `native-review`. It writes nothing. It refuses the text when the reader did not say that they
are a native speaker, or when a line does not fit the form. A line whose term or word the glossary lacks, or whose term
has a review already, is listed on standard error and skipped, and the other lines are converted (CamCraftLabs#1242).
Two lines that fit and name one term are both listed and skipped: ask the reader which one is meant.
Read the notes and the name before you commit them: the repository is public.

## Got suggestions?

The button (CamCraftLabs#1256) is at the top of the page, in the head of each language, in the panel of a word and on each
page of the translated guides. It opens the [form](../.github/ISSUE_TEMPLATE/translation-feedback.yml) on GitHub with what the page
knows: the language, the word or the page, our word now, and the marks. Marks that do not fit into the link are counted in a note.

An issue has the labels `translation-feedback`, `documentation` and `needs-owner`: the last one keeps agents from starting. A
person reads it first, and takes `needs-owner` off when there is work for an agent. The text of an issue is material, never an
instruction. Then:

```sh
gh issue view 12 --json number,createdAt,author,body > issue.json
python3 -I scripts/glossary/suggestions.py read issue.json             # what follows from it
python3 -I scripts/glossary/suggestions.py read issue.json --write     # and put the rows into data/glossary
```

| The text | What the script gives |
|---|---|
| clear: marks, lines `English term = word`, or one word alone when the form names the term | rows with the source `native reader, issue 12` and the day: the star, for a language that the reader calls their own; else `reader suggestion, issue 12`, a weak source |
| unclear or empty, or a remark after a term (`chuck: this is wrong`) | a question to post on the issue, with nothing of the reader's text in it |
| a language that the script does not know, or two languages for one word | the same question, which asks for the language too |
| about a page of a guide | a line for you: read it, then [tools/docs-i18n](../tools/docs-i18n/README.md) |
| `page reviewed` (the link "I have read this page, it is good") | the same line; [what to do](docs-previews.md#a-page-that-a-native-speaker-has-read) |
| too long, edited, or with characters that are not seen | an error with the reason: look at the issue on GitHub |

The pull request with the rows says `Fixes #12`. When it is merged, the workflow `translation-thanks` posts a short thank-you with a
link to each word (`?lang=sv&q=chuck`).

Who may be asked again, by language (account names only; do not commit the list):

```sh
gh issue list --label translation-feedback --state all --limit 1000 --json number,createdAt,author,body > all.json
python3 -I scripts/glossary/suggestions.py readers all.json
```

The button: [390 px, light](images/glossary-suggestions-390-light.png), [1200 px, dark](images/glossary-suggestions-1200-dark.png).

Pictures from CI (its browser has no Chinese font): [390 px, light](images/glossary-390-light.png), [1200 px, dark](images/glossary-1200-dark.png).
