# Translate the texts of Machinability

The texts are in `crates/machinability/locales/<tag>/` (findings, fixes, settings, data files) and
`crates/machinability-plugin/locales/<tag>/` (the panel). English is in `src/text/en*` and in the data files. The tool
writes job files and checks answers; it calls no model (CamCraftLabs#1106).

1. Give the language a word list, `scripts/plugin-text/words/<tag>.json`: one word for one thing, from
   `data/glossary/<tag>*.tsv` where it has the right sense. Jobs that are answered apart then agree with each other.
2. Export the English and write the jobs, about 60 texts each:

   ```sh
   cargo run -q -p machinability --example machinability_texts > texts.json
   python3 scripts/plugin-text/catalog_jobs.py jobs --texts texts.json --crate machinability --lang nl --jobs jobs/1
   ```

   For the panel: `-p machinability-plugin --example machinability_plugin_texts` and `--crate machinability-plugin`.
3. Answer each `jobs/1/nl/NN.json` with a file `NN.answer.json`: `{id: text}`, or
   `{id: {"text": text, "other_sense": [terms]}}`.
4. Take the answers. Refused ones are named and stay open; their reasons are in `jobs/1/nl.again.json` for the next round:

   ```sh
   python3 scripts/plugin-text/catalog_jobs.py take --texts texts.json --crate machinability --lang nl --jobs jobs/1
   python3 scripts/plugin-text/catalog_jobs.py jobs --texts texts.json --crate machinability --lang nl --jobs jobs/2 --again jobs/1/nl.again.json
   ```

5. Let someone who did not translate read every text beside the English for changed meaning, and someone else the
   warnings and limits again. The checks cannot see a lost "not".
6. Add the language to the lists in `crates/machinability-web/web/index.html` and
   `crates/machinability-plugin/src/text/names.rs`, give it a row in `crates/machinability/tests/draft_words.rs`, and
   run the tests:

   ```sh
   cargo test -p machinability -p machinability-plugin --test translations
   cargo test --release -p machinability-web --test languages
   ```

An action has the same name in both crates (`fix.action.*` and the title of its `entry.fix-*`), and the tests check it. A
language that ends a sentence with another mark than "." has it in `findings::catalog::full_stop`, one with its own
rule for counts in `findings::plural`, and one with its own capitals (Turkish i and İ) in `findings::letters`.

A language whose counts need few and many (`findings::plural::has_forms`, today Russian) also gets jobs for the
derived `x.few` and `x.many` ids of every counted pair: the tool adds them to the job list, checks an answer against
the pair's other text, and `take` writes them into the locale files. `check` fails on a forms language that lacks
one of them.

A native speaker who has read a text adds its id to `_reviewed` at the top of its file:
`"_reviewed": ["wall.what", "wall.why"]`. The tool never replaces such a text.

The `_note` of each locale file says that no native speaker has reviewed the file. `take`
keeps a file's note while no text of it changes, and a file that gains or changes a text
carries the "Not reviewed by a native speaker" note again (CamCraftLabs#1690).
