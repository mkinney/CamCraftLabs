# Check a translated Markdown page

Before reviewing a translation, compare its protected literals with the English page:

```sh
python3 -I scripts/doc_translation/check.py english.md german.md
```

Exit 0 means the protected literal counters match. Exit 1 names the categories
that changed. Exit 2 means a file could not be read or the Markdown uses syntax
outside this check's supported subset. Neither input file is written.

The checker compares exact fenced blocks (including their language and newlines),
inline backtick spans, inline link/image destinations, HTTP/mailto autolinks,
reference definitions, and numeric strings. Duplicate counts matter. Link labels
can be translated; numbers in labels must match. Numeric punctuation stays exact:
`1.25` becoming `1,25` is reported for a person to resolve.

This is a conservative pre-review tool, not a Markdown parser or a translation
approval. HTML, indented code, escapes, templates, reference-link uses, unmatched
backticks and leftover bracket syntax are refused. Some valid Markdown is refused.
Use it on simple prose pages; a dialect-aware parser is needed for the full docs.

A match does not establish that a number still describes the same thing: literals
may move within the page. Plain-text filenames, unit spelling, command names
outside code spans, glossary terms, prose omissions and translation meaning are
not checked. Review those separately. In particular, `10 mm` becoming `10 cm`
does not change its numeric string and is not detected. Do not use this tool as
the sole gate for publishing machining instructions.

CamCraftLabs#768 remains open for segment extraction and hashing, translation
memory, complete dialect and unit protection, glossary enforcement, the three
language pilot, and the cost/site plan. This command sends nothing to a service
and publishes nothing to CamCraft.

Run the synthetic regression cases:

```sh
python3 -m unittest discover -s scripts/doc_translation -v
```
