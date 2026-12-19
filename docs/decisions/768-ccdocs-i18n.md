---
issue: 768
summary: "Docs translation: hashed segments, code, links and app labels behind tokens, numbers unchanged in every language, glossary violations reported, no model client in the tool"
---

## CamCraftLabs#768 - a pipeline for translated CamCraft docs

**Decided.**

- *Memory format.* One JSON line per segment: `hash`, `source`, `text`, `model`, `date`, `reviewed`, `other_sense`; one file per language and page. The hash is over the English text with its code and links, so any change opens the segment again. `reviewed` starts as `no`; the tool never replaces a `yes`. Both review rules of the issue work with it.
- *Numbers stay as the source writes them*, with the decimal point, also in German and French. The pages hold wire offsets, limits and coordinates beside G-code blocks. A changed digit, sign or unit refuses the segment. The unit is compared with its denominator: `mm/rev` and `mm/min` are different feeds.
- *Code blocks* are copied, fenced or indented by four columns (counted from the text of the list item they are in).
- *HTML and comments* are copied as whole blocks. The translator is a model and the pages are published, so an answer that adds HTML, a comment, a template call, code or a link of its own is refused: an added `<!--` would hide the rest of a page. A backslash that is added, lost or moved to another sign is refused too, because it switches code or a link off. `check` compares every copied line of the built page with the English page.
- *Tokens.* Inline code, link targets, file names, issue numbers and app labels never reach the translator as text. An app label is shown as the app shows it: translated where CamCraft ships a catalogue (zh-CN today), English elsewhere. A translated label that the app does not show would send the reader to a button that is not there. The memory holds the English label and `build` fills in the shown one, so a renamed label needs a new build and no new translation.
- *Glossary.* Only `high` and `medium` rows, and native reviews, are enforced. A violation is reported and the segment is kept; `--strict-glossary` makes it an error. The translator can declare another sense, and the report counts these apart.
- *No model client.* The tool writes job files and reads answer files. No key, no vendor code, no new dependency.
- *Notice.* A page with an unreviewed segment says that it is a machine translation and that the English page is right if the two differ.
- *Licence.* CamCraft and Labs are both Apache-2.0. The memory holds CamCraft's English sentences next to our translations.

**Why.** A wrong offset in a translated page can break a wire or a part, and a reader cannot see it in a language that the maintainers do not read. So everything that can be compared by a program is compared, first per segment and then again on the built page without the memory. The seeded-fault tests change a digit, a sign, a unit, a link, a heading level and a code block, and each is found. The glossary is words without senses: `face` is a surface, an operation and a verb, so a hard error would push a translator to a wrong word.

**Dropped.**

- Local decimal commas (`0,245 mm`): correct German and French style, but it can be copied into a control field or a G-code line that wants a point.
- A gettext or XLIFF file, or a Markdown library: a new dependency for a format that only this tool reads.
- One large memory file per language: far over 400 lines, and two PRs on two pages would conflict.

**Cost to change.** A new hash rule or a different segment split opens segments again: they must be matched by `source` or translated again. A new field in the record changes `memory.py` and the files. The number rule can change per language later, with a new translation of the segments that have decimals.
