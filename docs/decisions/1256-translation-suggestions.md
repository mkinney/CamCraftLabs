---
issue: 1256
summary: "\"Got suggestions?\" opens a public GitHub form, so the page still sends nothing; no reader's text reaches the glossary without a check and a person; the star needs the reader's own word that they are a native reader; others go to <lang>-reader.tsv, always low"
---

<!-- provenance: decision record for the button "Got suggestions?" (CamCraftLabs#1256, part 1); our own text. -->
## CamCraftLabs#1256 - Suggestions of readers

**What is public.** The button is a link to an issue form of this repository. The page sends nothing, and says so beside the
button. The form says that all of it is public and has no field for an e-mail address or a phone number. The glossary takes
the name to thank only when it has no address or number in it. The list of readers who may be asked again has account names
only. `suggestions.py readers` prints it from the issues; it is not a file here.

**Labels.** The form gives an issue `translation-feedback`, the kind label `documentation` and `needs-owner`. AGENTS.md asks for
one kind label on each new issue; CamCraftLabs#1256 asks that no agent starts by itself. `needs-owner` does the second: the
pick order skips it (CamCraftLabs#833). The person who reads the issue takes it off when there is work for an agent.

**Text from outside.** `suggestion_form.py` refuses the whole issue when a field is too long, when a heading of the form is
there twice, or when it has a control, direction or other unseen character. A word reaches a row only when it is made of
letters, digits and a few marks, at most 60 characters: no markup, no address, no formula. The reader's note is not
copied; the row names the issue. A line `term = text` with a word of an English opinion (`this is wrong`) gives no row, and the
script names each word that came from the free text, so that the person who reads looks for remarks in other languages. A
language that is typed and not understood gives no row: a guess could put a word into the wrong language. No text of an issue
reaches a shell, a file name, or a comment that we post. The script prints rows; `--write` puts them into the files, and a pull
request shows them to a second person.

**Data format.** Two sources are new:

| Who | File | Source | Reads as |
|---|---|---|---|
| says "this is my native language" for this language | `<lang>-review.tsv`, `<lang>-products-review.tsv` | `native reader, issue N` | `native-review`, the star |
| anybody else | `<lang>-reader.tsv` (new, origin `reader`) | `reader suggestion, issue N, <day>` | always `low`, after Wikidata |

`suggestion_thanks.py` finds the words of an issue by these two texts, so a change of them changes that script too. No `reader` row
reaches a CamCraft catalog proposal: `camcraft_terms.py` does not read the file.

**What can go wrong.** Anybody can say that they are a native reader, and a `native-review` row is above every book. The person who
reads the issue and the reviewer of the pull request are the check; the script says "as they say" to remind them.

**Length of a link.** Measured on 2026-12-24, signed out: GitHub puts the address of the form, encoded once more, into the
address of its sign-in page. At 6,895 characters the form was kept; at 7,645 it gave an error, and above that it forgot the
form. So a link is at most 6,600 characters in that encoding, and the marks that do not fit are counted in a note. The links of the
marks panel had no such limit and have it now.

**Dropped.** A script that writes the question on the issue by itself: a person reads the text first. A workflow that opens the
pull request, as for the support reports: a word needs a decision on its sense, and a support row does not.

**Open.** Part 2 of CamCraftLabs#1256, for people without a GitHub account, waits for the owner. All links to the form are made in
`suggest.py` and in `suggestion` of `glossary.js`.
