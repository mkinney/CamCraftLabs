<!-- provenance: report of the full docs translation run (xlate-ko-job); made by the driver, our own text. -->
# CamCraft docs in Korean: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `97e7fdadf5`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/ko` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/ko/user-guide` and `pilot/docs-full/ko/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

Third meaning read: yes. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 2 class A in 107 warning segments (1.87 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 1 | 1 | 0 | 0 / 0 (0) | 0 / 0 (0) | 0 / 0 (0) | 0 / 0 |
| site/content | 106 | 106 | 0 | 3 / 1 (4) | 2 / 0 (2) | 0 / 0 (0) | 0 / 4 |

## Glossary flags kept, with the reason

- `site/content` c359cb21fd25ca01: "post that tool as its own program" is the verb (to output the G-code), not the post-processor itself; "포스트 처리" says this correctly. (other sense: post)
- `site/content` 8aa7afdb01530c2a: "cuts a longer step short" is an idiom for limiting the step length, not a cutting action; 짧게 줄입니다 says this correctly. (other sense: cut)
- `site/content` 345e1c2066069800: "Undercut" occurs only in the operation name Slot Undercut, which stays in English; the text does not use the shop term by itself. (other sense: undercut)
- `site/content` 2aa76d08b931e040: 'round' is the adjective (circular) in 'round bar' and 'round sides'; 환봉 and 둥근 옆면 are correct, while 둥글기 means a convex edge fillet, which the bar does not have. (other sense: round)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 752 uses, 683 ok, 69 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 10593 uses, 9639 ok, 950 other sense, 4 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 6 | 24 | 180633 | 170867 | 42765 | 1.17 | 4 |
| glossary | 3 | 12 | 17243 | 40790 | 915 | 0.16 | 0 |
| read1 | 6 | 24 | 131457 | 155117 | 7871 | 1.24 | 1 |
| read2 | 6 | 24 | 121718 | 163827 | 6816 | 1.14 | 1 |
| read4 | 6 | 24 | 120745 | 163873 | 5826 | 1.12 | 1 |
| retry | 3 | 12 | 24588 | 48154 | 2954 | 0.13 | 0 |

Wall time: 2026-12-24 12:56 PST to 2026-12-24 12:59 PST. List price is what the tokens would cost on the API; the run used a subscription.
