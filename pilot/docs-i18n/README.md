<!-- provenance: results of the docs translation pilot (CamCraftLabs#768); our own text. -->
# Pilot: CamCraft's user guide in zh-CN, de, fr and ro

**Machine translation, read by no native speaker.** It stays in Labs. Nothing of it is in CamCraft. Each page starts
with a work-in-progress banner in its language and English, and ends with two "Suggest a change" links, which open an
issue form in Labs. The pages are listed in [pages/index.md](pages/index.md).

- Source: CamCraft `docs/user-guide` at `1a74f4d42a`, 8 pages, 11,677 words, 449 segments with words.
- Translators: Claude Sonnet 5.5, one agent per language, through the job files of [tools/docs-i18n](../../tools/docs-i18n/README.md). Romanian (#883) was added by the agent `labs-q883-qwen4`: one agent translated and checked with the tool's own checks; the four-pass review that #883 describes (Gemini draft, two local reviews, a Claude final pass) was **not** run.
- Glossary: `data/glossary` of PR #763 (the newest) when the first three languages were made; the check below runs on the glossary of `main` today, which has grown since.
- [pages/](pages) has the pages, [memory/](memory) the segments, [check.json](check.json) the check, [usage.json](usage.json) the tokens. Relative links in the pages point to CamCraft files, so they do not open here.

`memory/de/guide--fundamentals--rigidity.jsonl` is a page of CamCraft's website (`site/content`) that #771 translated with Claude Opus 5.5. It is not one of the pilot's pages or numbers; a later run on the website uses it.

The plan for all languages is in [PLAN.md](PLAN.md).

## Why these languages

Terms with a word from a book, a termbase, a native review or a catalogue (the glossary of `main` today; the second number counts the terms that occur in the user guide):

| Language | Terms | In the guide |
|---|---:|---:|
| **zh-CN** | 322 | 139 |
| **de** | 299 | 127 |
| **fr** | 271 | 120 |
| ja | 248 | 110 |
| es | 246 | 106 |
| **ro** | 207 | 100 |
| sv | 202 | 96 |

## Check

| | zh-CN | de | fr | ro |
|---|---:|---:|---:|---:|
| Changed code block, inline code, link, issue number, number or structure | 0 | 0 | 0 | 0 |
| Segments left in English | 0 | 0 | 0 | 0 |
| Glossary terms to check | 873 | 801 | 739 | 745 |
| with a glossary word | 723 | 648 | 627 | 666 |
| declared another sense by the translator | 148 | 147 | 105 | 56 |
| **violations** | **2** | **6** | **7** | **23** |

The table is the state after corrections, and [check.json](check.json) is this run. The de and fr numbers moved since the first pilot run (#768): the glossary grew with the passes of #756, #781 and #810, so a few terms that were hints then are enforced now, and the old de `compensation` violation is gone (the glossary now allows *Korrektur*, which the text has). The de and fr translators ran the check themselves and corrected their answers. For zh-CN the check ran afterwards: it refused one segment for a wrong `other_sense` entry and later one for a doubled `2D`, and listed ten violations; the translator corrected all but two. Three more refusals were a fault of the tool (an issue number next to a Chinese character), now fixed with a test. A second German translation of the work origin page (#771) showed two wrong phrases in this one, now corrected: *im Luftschnitt* (an air cut) for "in the air", and *Nummern* for the WCS values. Reading the pages found six section references in fr and six in zh-CN that stayed in English; the build now translates them and the check looks for them.

The violations, each one a glossary gap, not a wrong word (the ro proposals are in [ro-proposals-883.md](../../data/glossary/ro-proposals-883.md), not applied):

| Language | Term | Why it stands |
|---|---|---|
| de | `entry` (4) | the glossary has only *Eintauchen* (plunging); the wire enters at an *Einstieg* |
| de | `boundary` (2) | the glossary has only *Begrenzung*; the text uses the *Grenz-* compounds *Grenzrollen* and *Datenschutzgrenzen* |
| zh-CN | `blind` (1) | the glossary has only words for a blind hole; the text has a blind pocket |
| zh-CN | `wire` (1) | inside the operation name Wire Contour |
| fr | `air` (2) | the glossary has only the noun phrase *passe à vide*; the text needs the adjective (*queues à vide*, an air extension of 4 mm) |
| fr | `exit` (2) | the glossary has only the noun *sortie*; the text has the verb *quitte* |
| fr | `WCS` (2) | "page WCS", the name of a page |
| ro | `face` (18) | the glossary has only the phrases *față a suprafeței*, *suprafață frontală*, *strunjire frontală*; the text needs *față* and *fețe* on their own (*fața de montare*, *fețele exterioare*) |
| ro | `condition` (2) | the glossary's *regim de așchiere* is a cutting condition; here "these conditions apply" are rules |
| ro | `blind` (1) | the glossary has only *gaură înfundată*; the text has a blind pocket (*buzunar înfundat*) |
| ro | `air` (1) | the glossary has only *așchiere în gol*; the text has the adjective in *cozile din gol* (air tails) |
| ro | `axis` (1) | the check wants the whole short word *axă*; the natural plural *axelor* can never contain it |

`other_sense` is the translator's own word. We read samples of the most frequent ones (14 terms per language) and found them right: *threading* a wire, *zero* steps, `PATH`, a *square* shape, a *tab* of a window. The rest is unread.

## Cost and time

The ro run has no token report (one agent, no saved usage), so it is not in these numbers; it is left out of the mean too.

| | zh-CN | de | fr | mean |
|---|---:|---:|---:|---:|
| Output tokens | 89,043 | 135,136 | 93,328 | 105,836 |
| Output tokens per 10k words | 76,255 | 115,728 | 79,925 | 90,636 |
| List price, USD | 1.50-1.97 | 2.02-2.57 | 1.48-1.93 | 1.67-2.15 |
| **List price per 10k words, USD** | 1.29-1.68 | 1.73-2.20 | 1.27-1.65 | **1.43-1.84** |
| Time, minutes | 9.3 | 12.2 | 8.4 | 10.0 |
| **Time per 10k words, minutes** | 8.0 | 10.5 | 7.2 | **8.6** |

- Words are English source words of the whole files (`wc -w`), as in the issue.
- The numbers include reading the jobs and glossary, the corrections and, for zh-CN, the waits between them. They do not include building the tool, or the coordinator's work.
- The rates come from seven saved runs of the same model whose reports give tokens and list price; they fit all seven exactly. None of them shows the price of a five-minute cache write, so the cost is a range: that write priced as plain input (low) or as a one-hour write (high).
- It is a list price. A run on a subscription uses its quota instead.

## Quality notes (read by a model, not by a native speaker)

- The text reads as technical prose. That is an impression from one page or part of a page per language, not a review; nobody compared the warnings one by one.
- **The glossary can push to a wrong word.** German "blind pocket" became *Tasche als Sacklochbohrung* (a pocket as a blind hole), because the check wants a word of `blind`. The check passes it. Also *Durchgangsloch* for a through-opening.
- French *poster* for "to post" is workshop slang at best; the glossary has no verb.
- "The HS-70A" is feminine and masculine on one French page.
- German keeps *Work* and *Piece* in English for the Agie objects.
- Missing in the glossary, all wire EDM or software words: trim (a skim pass), slug, threading a wire, wire entry, wire offset, offcut, joint, tool (MCP).
- Romanian kept 56 `other_sense` declarations (56 of 745 uses): the term occurs in the guide in a sense the glossary row does not cover (a UI *control* widget, the verb *insert*, a library *entry*, *turning* as rotating, a data *table*, a file *path*, a *square* shape). The list and the proposals are in [ro-proposals-883.md](../../data/glossary/ro-proposals-883.md).
- Ambiguous English that CamCraft could make clearer: "one millimetre plate, 40 by 30 by 10" (a plate in millimetres), "the contour stops there by name", "stale path", "the controller alternates travel".
