# Translate Moldability

The texts of a language are in `locales/<tag>.json` of `crates/mold` and
`crates/moldability-plugin` (whose `en.json` is the English, one flat object).
The texts that a mold report shares with machinability
(cards, pictures, part readers) are in `crates/machinability/locales/<tag>/`, in another
form: [catalog-translation.md](catalog-translation.md). A language needs both. One line
is one text:

```json
"draft.limit": {"from": "9d0e5a1c", "text": "mindestens {deg} deg"}
```

`from` is the key of the English text that the translation was made from. The
moldability page offers each language that has these files. The installed plugin
stays English until SolidCraft tells plugins its language.

## Correct a text

Change `text`. If you are a native speaker and have read it beside the English,
add `"reviewed": "2026-12-23"` (the date, no name): a new run then leaves it alone.

The `_note` of a catalog file says whether a native speaker has reviewed the whole file.
`merge` keeps the note of a catalog whose texts it leaves as they are; a merge that adds
or changes a machine text needs `--by`, which names the model, and puts the "Not reviewed
by a native speaker" note back. Without `--by` it writes nothing for that catalog, so a
review mark never covers a text that nobody named (CamCraftLabs#1690).

## Make or update a language

```sh
cargo run -p moldability-plugin --example mold_texts > texts.json
python3 scripts/plugin-text/translate.py jobs  --texts texts.json --lang de --out work/de
# answer each work/de/job-NN.json as work/de/answer-NN.json: {"<id>": "<translation>"}
python3 scripts/plugin-text/translate.py merge --texts texts.json --lang de --answers work/de --by "who, date"
cargo test -p moldability-plugin --test translations
cargo test -p mold --test languages
python3 scripts/plugin-text/translate.py pairs --texts texts.json --lang de --out work/de
```

A job has about 60 texts, with the place where each is shown and the shop terms of
`data/glossary`. Only texts that are missing, or whose English has changed, become
jobs. The rules for the translator are in `scripts/plugin-text/translate-rules.md`;
`scripts/plugin-text/senses/<tag>.json` gives the molding sense of plain words
(face, part, block) and the labels of the buttons.

`pairs` writes every text beside its English (`read-N.txt`) for a second reader who
looks only for a changed meaning, and the texts that warn or forbid once more
(`warn-N.txt`) for a third. `translate.py terms` lists texts without the glossary's
word for a term: a hint to look, not an error.

A new language also needs its own name in `NAMES` of `translate.py`.

A language whose counts need the forms (Russian: `findings::plural::has_forms`, CamCraftLabs#1106)
also gets the `x.few` and `x.many` id of every counted English pair `x.one`/`x.other`: the jobs
carry them with the pair's other English and a `form` field, `merge` writes them from the key of
that English, a new run does not replace a reviewed one, and the tests in
`crates/moldability-plugin/tests/translations.rs` hold them to the pair's other text. The counted
pairs of each crate are its `COUNTED` table (`crates/mold/src/catalog.rs`,
`crates/moldability-plugin/src/text.rs`), and a unit test of each crate refuses a counted English
pair that is not in the table.

Refs CamCraftLabs#1107.
