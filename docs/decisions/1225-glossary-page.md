---
issue: 1225
summary: "The shop-term glossary is a public page, /docs/glossary/, with the attribution of each source; the rows from EUR-Lex are left out; a reader's marks stay in the browser, and only a native speaker's text becomes review rows"
---

<!-- provenance: decision record for the glossary page (CamCraftLabs#1225); our own text. -->
## CamCraftLabs#1225 - The glossary page

**Sources on the public page.** A row has one word, its source and page, and our note. The terms of each source were
looked up on 2026-12-24:

| Source | What was read | On the page |
|---|---|---|
| IATE | [legal notice](https://iate.europa.eu/assets/i18n/en/static_pages/legal-notice.html): the data of the downloads "is not copyright protected"; copying from the website or the search is forbidden. Our rows come from the download | yes, with "Terminology from IATE, © European Union" and "Download IATE, European Union, 2019" |
| TERMIUM Plus | [licence](https://open.canada.ca/en/open-government-licence-canada) and dataset page: reuse allowed, also commercial, with the statement "Contains information licensed under the Open Government Licence – Canada" and a link | yes, with both |
| Wikidata | [licensing page](https://www.wikidata.org/wiki/Wikidata:Licensing): structured data is CC0 | yes |
| SolidCraft, CamCraft catalogs | MIT OR Apache-2.0; Apache-2.0 | yes, named, with the licences |
| Bureau of Indian Standards, English-Hindi glossary | [copyright policy](https://www.bis.gov.in/copyright-policy/?lang=en): free reproduction when the source is named (read through a summary of the page, not word for word) | yes, 8 rows, named |
| Regulation (EU) 2023/1230 on EUR-Lex | the EUR-Lex legal notice and its reuse page gave an empty answer | **no**: 8 rows (nl 5, sv 2, ro 1), `LEFT_OUT` in `glossary_data.py` |
| Open web pages of `<lang>-web.tsv` (1223-web-sources.md) | the licence column of `<lang>-web-sources.tsv`, not the pages again: TERMCAT CC BY 3.0, Elhuyar ZTH CC BY-SA 4.0, Mašinstvo CC BY 4.0, Xunta de Galicia reuse with the source named; Ekaia and OCW CC BY-NC-SA (some papers contradict themselves); most state none, some reserve all rights | yes, single words; each with the page, the date read and the file that has its address and licence (`check_site.py` lets no unknown host on the site); the four open publishers are named on the page |
| Books, dictionaries, makers' manuals | no reuse licence; the word and its page only, as in the repository (593-shop-term-glossary.md) | yes |

When someone has read the EUR-Lex terms, the rows come back by removing one entry of `LEFT_OUT`.

**A native doubt.** A term that a native reader marked `unsure` or `see-note` shows no word as good, whatever the
other sources say: the same rule as in `camcraft_terms.py`.

**Feedback.** The page sends nothing, so it needs no server and holds no personal data. The reader copies a text or
opens the public issue form. The name is optional. `page_feedback.py` makes `native-review` rows only from a text that
says `Native speaker: yes`, because that origin ranks above every book; it prints the rows, and a person commits them.

**Data format.** A line of the text is `language | term | present word | right` or `... | better: word | note`. The
page and `page_feedback.py` share it; a word with `|` stops the build.

**Dropped.** One file per language: all words together are under 2 MB, and the search needs every language.
