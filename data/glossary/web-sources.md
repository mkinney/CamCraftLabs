# Web sources (CamCraftLabs#1223)

For languages with no book in the library and no IATE or TERMIUM file. The ranks 1 to 150 are looked up on open public
pages: national termbases, curricula and teaching texts of schools and universities, journals, makers' pages.

Languages that have books get these files too, for the words that were doubtful (CamCraftLabs#1244): terms of any rank, and an
older row may become `low` when two publishers have another word. The rules that differ are in
[the decision](../../docs/decisions/1244-web-check.md); there, `<lang>-web.md` lists the terms looked up, not the top 150.

| File | What it has |
|---|---|
| `<lang>-web.tsv` | native terms read on those pages, with the place; same columns as `<lang>-books.tsv` |
| `<lang>-web-sources.tsv` | the pages that `<lang>-web.tsv` cites: id, kind, language, citation, URL, licence as the source states it, date read |
| `<lang>-web-rejected.tsv` | words read on those pages in another sense, with that sense; no script exports it |
| `<lang>-web.md` | the result: how many of the top 150 terms have a source, which pages used another word, what could not be read, paid books for the owner to decide |

- One reader opens the source and proposes a word with the place and the sentence; a second reader opens the same place and
  checks the sense. The sentence is not committed. The readers are Claude models, not native speakers.
- `high`: two independent publishers use the word in the shop sense, and the note says `agrees with ...`. `medium`: one
  publisher. `low`: a near or unclear sense, a page that is probably a translation, or a private page; the note says why.
- No row comes from Wikipedia, from a site whose robots.txt or terms refuse automated reading, or from a text that somebody
  else than its author, school or publisher put online. `<lang>-web.md` lists what was left out, so a person can read it.
- `licence` is what the source says; `not stated` is an answer. Only single terms are taken.
- `termbase.py` reads these rows as books. `camcraft_i18n.py` does not read them.
