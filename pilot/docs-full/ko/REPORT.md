<!-- provenance: report of the full docs translation run (xlate-ko-job); made by the driver, our own text. -->
# CamCraft docs in Korean: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `e2ef5d822b`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/ko` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/ko/user-guide` and `pilot/docs-full/ko/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

Third meaning read: no. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 0 class A in 65 warning segments (0.00 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 1 | 1 | 0 | 0 / 0 (0) | 0 / 0 (0) | not run | 0 / 0 |
| site/content | 64 | 64 | 0 | 0 / 0 (0) | 0 / 1 (1) | not run | 0 / 1 |

## Glossary flags kept, with the reason

- `site/content` 5b4707d5cef06814: "Cut" occurs only in "Cut Z", the name of an app field that stays in English; the segment has no other "cut" to translate. (other sense: cut)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 786 uses, 715 ok, 69 other sense, 2 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 10865 uses, 9845 ok, 941 other sense, 79 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 4 | 16 | 110771 | 104765 | 21229 | 0.67 | 2 |
| glossary | 1 | 4 | 5266 | 13117 | 303 | 0.05 | 0 |
| read1 | 4 | 16 | 74868 | 87186 | 2937 | 0.68 | 1 |
| read2 | 4 | 16 | 66997 | 95883 | 3762 | 0.63 | 1 |
| retry | 1 | 4 | 7936 | 16263 | 513 | 0.04 | 0 |

Wall time: 2026-12-25 07:56 PST to 2026-12-25 07:58 PST. List price is what the tokens would cost on the API; the run used a subscription.
