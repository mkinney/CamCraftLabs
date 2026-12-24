<!-- provenance: the rule for capitals in the shop-term glossary (CamCraftLabs#1247); our own text. -->
# Capitals in the glossary

A word of the glossary stands as it stands inside a sentence, as in a dictionary: `configuración`, not `CONFIGURACIÓN`.
A menu, a heading or a table of a book may write it in another way; the row's source leads to that place. The rule holds for the
columns `native_term`, `shown_term` and `reviewer_term` of every file. A note and the files of rejected words quote
their source, so they keep its spelling.

| Language | Rule |
|---|---|
| all | lower case |
| all | an abbreviation, a code, and what comes from a name keep their capitals: `KEEP` in `scripts/glossary/word_case.py`, a short list |
| all | an English term that the shops keep has the spelling of the English term |
| German | a noun has a capital; an adjective, a preposition and a verb have none |
| German | an infinitive is a noun when it names the operation (*roughing*: `Schruppen`), and a verb for a term that means "to do ..." (*extrude*: `extrudieren`); `DE_VERB_TERMS` lists those terms |
| Turkish | `İ` becomes `i`, and `I` becomes `ı` |
| scripts without capitals | nothing to change; Latin letters among them follow the rules above (`T溝`) |

```sh
python3 -I scripts/glossary/word_case.py check                # names each word that breaks a rule
python3 -I scripts/glossary/word_case.py fix                  # corrects them, and changes nothing else
python3 -I scripts/glossary/word_case.py compare origin/main  # shows that only capitals differ from a commit
```

`test_word_case.py` runs the check. When it names a word that is right (a new abbreviation, a maker's name), add the
word to `KEEP`. The check cannot know every German noun: it finds German adjectives, small words and verbs by
their form, and it does not find a noun that lacks its capital.

Two words of one term that differ only by capitals are one word: both rows stay, each with its source, and the
glossary page shows the word once with both sources. A reader's mark with the old capitals still finds its word
(`page_feedback.py`).
