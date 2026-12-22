<!-- provenance: results of the docs translation pilot (CamCraftLabs#768); our own text. -->
# Pilot: CamCraft's user guide in zh-CN, de and fr

**Machine translation, read by no native speaker.** It stays in Labs. Nothing of it is in CamCraft. Each page starts
with a work-in-progress banner in its language and English, and ends with two "Suggest a change" links, which open an
issue form in Labs. The pages are listed in [pages/index.md](pages/index.md).

- Source: CamCraft `docs/user-guide` at `1a74f4d42a`, 8 pages, 11,677 words, 449 segments with words.
- Translator: Claude Sonnet 5.5, one agent per language, through the job files of [tools/docs-i18n](../../tools/docs-i18n/README.md).
- Glossary: `data/glossary` of PR #763 (the newest). The check gives the same result with the glossary of `main`.
- [pages/](pages) has the pages, [memory/](memory) the segments, [check.json](check.json) the check, [usage.json](usage.json) the tokens. Relative links in the pages point to CamCraft files, so they do not open here.
- **Romanian (ro)** came later (CamCraftLabs#883), the same 8 pages at the same commit, made another way: a Gemini draft, two reviews by a local open model, and a Claude final pass. Not natively reviewed either. How, the check and the remaining violations: [ro-final-pass.md](ro-final-pass.md); glossary changes it proposes (not applied): [ro-glossary-proposals.md](ro-glossary-proposals.md). The tables below are for zh-CN, de and fr only.
- **The zh-CN, de and fr pages went through the same review passes** (CamCraftLabs#923): a meaning review and a page review by the local open model (Qwen4), and a Claude final pass that decided every flag and sent the agreed corrections through `apply`. Not natively reviewed either. How, the verdicts and the remaining violations: [zh-CN-final-pass.md](zh-CN-final-pass.md), [de-final-pass.md](de-final-pass.md), [fr-final-pass.md](fr-final-pass.md); glossary changes proposed (not applied): [zh-CN-glossary-proposals.md](zh-CN-glossary-proposals.md), [de-glossary-proposals.md](de-glossary-proposals.md), [fr-glossary-proposals.md](fr-glossary-proposals.md).
- **Dutch (nl)** came later (CamCraftLabs#921), the same 8 pages at the same commit, the same way: a Grok draft, two reviews by a local open model, first decisions by the agent that did the work (`labs-q921-qwen4`), and a Claude final pass. Not natively reviewed either. How, the check and the remaining violations: [nl-final-pass.md](nl-final-pass.md); glossary changes it proposes (not applied): [nl-glossary-proposals.md](nl-glossary-proposals.md).
- **Japanese (ja)** came later (CamCraftLabs#922), the same 8 pages at the same commit, made another way: a Grok draft (the Gemini CLI cannot run here), two reviews by a local open model, first decisions by the agent that did the work (`labs-q922-qwen4`), and a Claude final pass. Not natively reviewed either. How, the check and the terms: [ja-final-pass.md](ja-final-pass.md); glossary changes it proposes (not applied): [ja-glossary-proposals.md](ja-glossary-proposals.md). The tables below are for zh-CN, de and fr only.
- **Swedish (sv)** came later (CamCraftLabs#920), the same 8 pages at the same commit, made another way: a Grok draft (the Gemini CLI is retired), two reviews by a local open model, and a Claude final pass. Not natively reviewed either. How, the check and the terms: [sv-final-pass.md](sv-final-pass.md); glossary changes it proposes (not applied): [sv-glossary-proposals.md](sv-glossary-proposals.md). The tables below are for zh-CN, de and fr only.

`memory/de/guide--fundamentals--rigidity.jsonl` is a page of CamCraft's website (`site/content`) that #771 translated with Claude Opus 5.5. It is not one of the pilot's pages or numbers; a later run on the website uses it.

The plan for all languages is in [PLAN.md](PLAN.md).

## Why these three languages

Terms with a word from a book, a termbase, a native review or a catalogue (PR #763 glossary, 300 ranked terms; the second number counts the terms that occur in the user guide):

| Language | Terms | In the guide |
|---|---:|---:|
| **zh-CN** | 287 | 143 |
| **de** | 265 | 134 |
| **fr** | 232 | 119 |
| ja | 229 | 113 |
| es | 205 | 105 |
| sv | 163 | 94 |

## Check

| | zh-CN | de | fr |
|---|---:|---:|---:|
| Changed code block, inline code, link, issue number, number or structure | 0 | 0 | 0 |
| Segments left in English | 0 | 0 | 0 |
| Glossary terms to check | 873 | 801 | 739 |
| with a glossary word | 722 | 649 | 626 |
| declared another sense by the translator | 149 | 147 | 106 |
| **violations** | **2** | **5** | **7** |

The table is the state after the corrections of the #923 final passes (the check was regenerated for all languages at the pilot commit). The de and fr numbers differ from the ones the #773 translators left because the glossary review of #756 merged after the ro pilot regenerated the report: de lost the *compensation* violation and gained two *boundary* ones (one of the two is fixed by the #923 pass), fr gained the *air* and *exit* ones. The de and fr translators ran the check themselves and corrected their answers. For zh-CN the check ran afterwards: it refused one segment for a wrong `other_sense` entry and later one for a doubled `2D`, and listed ten violations; the translator corrected all but two. Three more refusals were a fault of the tool (an issue number next to a Chinese character), now fixed with a test. A second German translation of the work origin page (#771) showed two wrong phrases in this one, now corrected: *im Luftschnitt* (an air cut) for "in the air", and *Nummern* for the WCS values. Reading the pages found six section references in fr and six in zh-CN that stayed in English; the build now translates them and the check looks for them.

The violations:

| Language | Term | Why it stands |
|---|---|---|
| de | `entry` (4) | the glossary has only *Eintauchen* (plunging); the wire enters at an *Einstieg* |
| de | `boundary` (1) | the heading names app policy limits (*Datenschutzgrenzen*), not geometric boundaries |
| zh-CN | `blind` (1) | the glossary has only words for a blind hole; the text has a blind pocket |
| zh-CN | `wire` (1) | inside the operation name Wire Contour |
| fr | `air` (3) | the glossary row is an air-cutting pass (*passe à vide*); the pages mean the place (*dans l'air*) |
| fr | `exit` (2) | the glossary word *sortie* is the noun; the text has the verb *quitte* |
| fr | `WCS` (2) | "page WCS", the name of a page |

Each of these is explained, with the segment, in the language's final-pass file, and proposed, not applied, in its
glossary-proposals file.

`other_sense` is the translator's own word. We read samples of the most frequent ones (14 terms per language) and found them right: *threading* a wire, *zero* steps, `PATH`, a *square* shape, a *tab* of a window. The rest is unread.

## Cost and time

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
- Ambiguous English that CamCraft could make clearer: "one millimetre plate, 40 by 30 by 10" (a plate in millimetres), "the contour stops there by name", "stale path", "the controller alternates travel".
